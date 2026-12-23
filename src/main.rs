#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arboard::Clipboard;
use base64::Engine as _;
use image::ImageEncoder;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, State, WebviewWindow, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

/// قاعدة البيانات مشتركة بين الواجهة وخيط مراقبة الحافظة.
struct Db(Arc<Mutex<Connection>>);

/// هل السجل مقفل بكلمة مرور الآن؟
struct LockState(Arc<Mutex<bool>>);

/// آخر نص نُسخ من داخل التطبيق، حتى لا يُعاد إدخاله في السجل.
static IGNORE_NEXT: Mutex<Option<(String, std::time::Instant)>> = Mutex::new(None);

/// معرّف اختصار «اللصق الفوري» (Ctrl+Shift+B افتراضيًا).
static QUICK_PASTE_ID: Mutex<Option<u32>> = Mutex::new(None);

/// الاختصار المسجّل حاليًا للصق الفوري (لتغييره لاحقًا).
static QUICK_HOTKEY: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize)]
struct Clip {
    id: i64,
    kind: String,
    content: String,
    len: i64,
    pinned: bool,
    created: i64,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// رقم تسلسل الحافظة: يتغيّر فقط عند تغيّر محتواها.
fn clipboard_sequence() -> u32 {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }
    unsafe { GetClipboardSequenceNumber() }
}

fn classify(text: &str) -> &'static str {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.") {
        return "link";
    }
    const CODE_MARKERS: [&str; 16] = [
        "fn ", "let ", "const ", "=>", "();", "{}", "</", "def ", "class ", "#include",
        "SELECT ", "import ", "public ", "private ", "function ", "```",
    ];
    if CODE_MARKERS.iter().any(|m| t.contains(m)) {
        return "code";
    }
    "text"
}

fn init_db(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA secure_delete=ON;
         CREATE TABLE IF NOT EXISTS clips (
             id         INTEGER PRIMARY KEY AUTOINCREMENT,
             kind       TEXT NOT NULL,
             content    TEXT NOT NULL,
             pinned     INTEGER NOT NULL DEFAULT 0,
             created    INTEGER NOT NULL,
             image_path TEXT
         );
         CREATE INDEX IF NOT EXISTS idx_clips_created ON clips(created DESC);
         CREATE TABLE IF NOT EXISTS settings (
             key   TEXT PRIMARY KEY,
             value TEXT NOT NULL
         );
         INSERT OR IGNORE INTO settings (key, value) VALUES ('max_items', '2000');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('ignore_secrets', '1');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('click_copy', '1');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('opacity', '96');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('hotkey', 'ctrl+shift+v');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('quick_hotkey', 'ctrl+shift+b');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('paste_on_enter', '0');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('sync_enabled', '0');
         INSERT OR IGNORE INTO settings (key, value) VALUES ('sync_folder', '');",
    )?;
    // ترقية قواعد البيانات القديمة
    let _ = conn.execute("ALTER TABLE clips ADD COLUMN image_path TEXT", []);
    Ok(())
}

fn get_setting(conn: &Connection, key: &str, default: &str) -> String {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0))
        .optional()
        .ok()
        .flatten()
        .unwrap_or_else(|| default.to_string())
}

/// تخمين بسيط: نص قصير بلا مسافات فيه حروف وأرقام ورموز = غالبًا كلمة سر.
fn looks_secret(text: &str) -> bool {
    let t = text.trim();

    // علامات معروفة للمفاتيح والرموز الحساسة
    const MARKERS: [&str; 10] = [
        "-----BEGIN", "PRIVATE KEY", "sk-", "ghp_", "AKIA", "xox", "AIza", "password:",
        "password=", "secret:",
    ];
    if MARKERS.iter().any(|m| t.contains(m)) {
        return true;
    }

    if t.chars().any(char::is_whitespace) || !(8..=256).contains(&t.len()) {
        return false;
    }
    let has_digit = t.chars().any(|c| c.is_ascii_digit());
    let has_alpha = t.chars().any(|c| c.is_ascii_alphabetic());
    let has_symbol = t.chars().any(|c| !c.is_ascii_alphanumeric());
    (has_digit && has_alpha && has_symbol) || (has_digit && has_alpha && t.len() >= 16)
}

// ───────────────────────── الأوامر ─────────────────────────

fn query_clips(conn: &Connection, query: &str, filter: &str, range: &str) -> rusqlite::Result<Vec<Clip>> {
    let mut sql = String::from(
        "SELECT id, kind,
                CASE WHEN kind = 'image' THEN content ELSE substr(content, 1, 600) END,
                CASE WHEN kind = 'image' THEN 0 ELSE length(content) END,
                pinned, created
         FROM clips WHERE 1=1",
    );
    let mut args: Vec<String> = Vec::new();

    // كل كلمة يجب أن توجد (بحث متعدد الكلمات)
    for term in query.trim().to_lowercase().split_whitespace() {
        sql.push_str(" AND lower(content) LIKE ? ESCAPE '\\'");
        let escaped = term.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        args.push(format!("%{escaped}%"));
    }

    match range {
        "today" => sql.push_str(" AND date(created/1000,'unixepoch','localtime') = date('now','localtime')"),
        "week" => sql.push_str(" AND created >= (strftime('%s','now','-7 days')*1000)"),
        "month" => sql.push_str(" AND created >= (strftime('%s','now','-30 days')*1000)"),
        _ => {}
    }

    match filter {
        "pinned" => sql.push_str(" AND pinned = 1"),
        "link" => sql.push_str(" AND kind = 'link'"),
        "code" => sql.push_str(" AND kind = 'code'"),
        "text" => sql.push_str(" AND kind = 'text'"),
        "image" => sql.push_str(" AND kind = 'image'"),
        _ => {}
    }

    sql.push_str(" ORDER BY pinned DESC, created DESC LIMIT 400");

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), |row| {
        Ok(Clip {
            id: row.get(0)?,
            kind: row.get(1)?,
            content: row.get(2)?,
            len: row.get(3)?,
            pinned: row.get::<_, i64>(4)? != 0,
            created: row.get(5)?,
        })
    })?;

    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

#[tauri::command]
fn list_clips(db: State<'_, Db>, query: String, filter: String, range: String) -> Result<Vec<Clip>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    query_clips(&conn, &query, &filter, &range).map_err(|e| e.to_string())
}

/// ينسخ عنصرًا من السجل إلى الحافظة ويرفعه إلى الأعلى.
fn copy_entry(db: &Db, id: i64) -> Result<(), String> {
    let (kind, content, image_path): (String, String, Option<String>) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT kind, content, image_path FROM clips WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?
    };

    if kind == "image" {
        let path = image_path.ok_or("image file missing")?;
        copy_image_to_clipboard(&path)?;
        if let Ok(conn) = db.0.lock() {
            let _ = conn.execute("UPDATE clips SET created = ?1 WHERE id = ?2", params![now_ms(), id]);
        }
        return Ok(());
    }

    // علّم المراقب أن هذا النص جاء من التطبيق نفسه
    if let Ok(mut guard) = IGNORE_NEXT.lock() {
        *guard = Some((content.clone(), std::time::Instant::now()));
    }

    let mut clipboard = Clipboard::new().map_err(|e| {
        if let Ok(mut guard) = IGNORE_NEXT.lock() {
            *guard = None;
        }
        e.to_string()
    })?;
    let mut result = clipboard.set_text(content.as_str());

    // الحافظة قد تكون مشغولة لحظيًا بتطبيق آخر: أعد المحاولة بهدوء
    let mut attempts = 0;
    while result.is_err() && attempts < 6 {
        std::thread::sleep(Duration::from_millis(35));
        result = clipboard.set_text(content.as_str());
        attempts += 1;
    }

    if let Err(err) = result {
        if let Ok(mut guard) = IGNORE_NEXT.lock() {
            *guard = None;
        }
        return Err(err.to_string());
    }

    if let Ok(conn) = db.0.lock() {
        let _ = conn.execute(
            "UPDATE clips SET created = ?1 WHERE id = ?2",
            params![now_ms(), id],
        );
    }
    Ok(())
}

#[tauri::command]
fn copy_clip(db: State<'_, Db>, id: i64) -> Result<(), String> {
    copy_entry(&db, id)
}

/// يعيد النص الكامل لعنصر واحد (القائمة تعيد معاينة قصيرة فقط).
#[tauri::command]
fn get_clip(db: State<'_, Db>, id: i64) -> Result<String, String> {
    let (kind, content, image_path): (String, String, Option<String>) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT kind, content, image_path FROM clips WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?
    };

    if kind == "image" {
        let path = image_path.ok_or("image file missing")?;
        let png = std::fs::read(path).map_err(|e| e.to_string())?;
        Ok(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        ))
    } else {
        Ok(content)
    }
}

#[tauri::command]
fn set_pinned(db: State<'_, Db>, id: i64, pinned: bool) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE clips SET pinned = ?1 WHERE id = ?2",
        params![pinned as i64, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn delete_clip(db: State<'_, Db>, id: i64) -> Result<(), String> {
    let image_path: Option<String> = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let image_path: Option<String> = conn
            .query_row("SELECT image_path FROM clips WHERE id = ?1", params![id], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?
            .flatten();
        conn.execute("DELETE FROM clips WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        image_path
    };
    if let Some(path) = image_path {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

#[tauri::command]
fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.set_skip_taskbar(true).map_err(|e| e.to_string())?;
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn start_dragging(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
fn minimize_window(window: WebviewWindow) -> Result<(), String> {
    // عند التصغير تظهر أيقونة التطبيق في شريط المهام
    window.set_skip_taskbar(false).map_err(|e| e.to_string())?;
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

// ───────────────────────── الإعدادات ─────────────────────────

#[tauri::command]
fn get_settings(db: State<'_, Db>) -> Result<HashMap<String, String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT key, value FROM settings").map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;

    let mut map = HashMap::new();
    for row in rows {
        let (k, v) = row.map_err(|e| e.to_string())?;
        map.insert(k, v);
    }
    Ok(map)
}

#[tauri::command]
fn set_setting(db: State<'_, Db>, key: String, value: String) -> Result<(), String> {
    const ALLOWED: [&str; 10] = [
        "max_items",
        "ignore_secrets",
        "click_copy",
        "opacity",
        "theme",
        "hotkey",
        "quick_hotkey",
        "paste_on_enter",
        "sync_enabled",
        "sync_folder",
    ];
    if !ALLOWED.contains(&key.as_str()) {
        return Err("unknown setting".into());
    }
    if key == "max_items" {
        match value.parse::<i64>() {
            Ok(v) if v >= 1 => {}
            _ => return Err("max_items must be a positive number".into()),
        }
    }
    if key == "opacity" {
        match value.parse::<i64>() {
            Ok(v) if (10..=100).contains(&v) => {}
            _ => return Err("opacity must be between 10 and 100".into()),
        }
    }
    if key == "theme" && !["dark", "light", "sunset", "system"].contains(&value.as_str()) {
        return Err("unknown theme".into());
    }
    if key == "hotkey" || key == "quick_hotkey" {
        let valid = !value.is_empty()
            && value.len() < 64
            && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '+');
        if !valid {
            return Err("invalid hotkey".into());
        }
    }
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;

    // تقليل الحد يحذف العناصر الزائدة فورًا
    if key == "max_items" {
        prune_clips(&conn);
    }
    Ok(())
}

#[derive(Serialize)]
struct Stats {
    count: i64,
    bytes: i64,
}

#[tauri::command]
fn counts(db: State<'_, Db>) -> Result<HashMap<String, i64>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut map: HashMap<String, i64> = HashMap::new();

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM clips", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    map.insert("all".into(), total);

    let pinned: i64 = conn
        .query_row("SELECT COUNT(*) FROM clips WHERE pinned = 1", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    map.insert("pinned".into(), pinned);

    let mut stmt = conn
        .prepare("SELECT kind, COUNT(*) FROM clips GROUP BY kind")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (kind, n) = row.map_err(|e| e.to_string())?;
        map.insert(kind, n);
    }

    Ok(map)
}

#[tauri::command]
fn stats(db: State<'_, Db>) -> Result<Stats, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM clips", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let page_count: i64 = conn.query_row("PRAGMA page_count", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    let page_size: i64 = conn.query_row("PRAGMA page_size", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    Ok(Stats { count, bytes: page_count * page_size })
}

#[tauri::command]
fn clear_clips(db: State<'_, Db>) -> Result<(), String> {
    let paths: Vec<String> = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let paths: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT image_path FROM clips WHERE image_path IS NOT NULL")
                .map_err(|e| e.to_string())?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
            rows.filter_map(|r| r.ok()).collect()
        };
        conn.execute("DELETE FROM clips", []).map_err(|e| e.to_string())?;
        paths
    };
    for path in paths {
        let _ = std::fs::remove_file(path);
    }
    if let Ok(conn) = db.0.lock() {
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;");
    }
    Ok(())
}

// ─────────────────── التشغيل مع ويندوز ───────────────────

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Loqta";

fn autostart_is_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(RUN_KEY)
        .map(|k| k.get_value::<String, _>(RUN_NAME).is_ok())
        .unwrap_or(false)
}

fn apply_autostart(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(RUN_KEY).map_err(|e| e.to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        key.set_value(RUN_NAME, &format!("\"{}\" --hidden", exe.display()))
            .map_err(|e| e.to_string())
    } else {
        let _ = key.delete_value(RUN_NAME);
        Ok(())
    }
}

#[tauri::command]
fn autostart_enabled() -> bool {
    autostart_is_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<(), String> {
    apply_autostart(enabled)
}

// ───────────────────── مراقبة الحافظة ─────────────────────

/// يحذف العناصر الزائدة عن الحد مع ملفات الصور الخاصة بها.
fn prune_clips(conn: &Connection) {
    let max_items: i64 = get_setting(conn, "max_items", "2000")
        .parse()
        .unwrap_or(2000)
        .max(1);

    let paths: Vec<String> = {
        let Ok(mut stmt) = conn.prepare(
            "SELECT image_path FROM clips
             WHERE pinned = 0 AND image_path IS NOT NULL AND id NOT IN
               (SELECT id FROM clips WHERE pinned = 0 ORDER BY created DESC LIMIT ?1)",
        ) else {
            return;
        };
        let rows = stmt.query_map(params![max_items], |r| r.get::<_, String>(0));
        match rows {
            Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    };

    let _ = conn.execute(
        "DELETE FROM clips WHERE pinned = 0 AND id NOT IN
            (SELECT id FROM clips WHERE pinned = 0 ORDER BY created DESC LIMIT ?1)",
        params![max_items],
    );

    for path in paths {
        let _ = std::fs::remove_file(path);
    }
}

fn store_clip(db: &Arc<Mutex<Connection>>, text: &str) {
    let Ok(conn) = db.lock() else { return };

    // نفس النص موجود مسبقًا: ارفعه للأعلى بدل تكراره
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM clips WHERE content = ?1)",
            params![text],
            |r| r.get(0),
        )
        .unwrap_or(false);
    if exists {
        let _ = conn.execute(
            "UPDATE clips SET created = ?1 WHERE content = ?2",
            params![now_ms(), text],
        );
        return;
    }

    if get_setting(&conn, "ignore_secrets", "1") == "1" && looks_secret(text) {
        return;
    }

    let kind = classify(text);
    let _ = conn.execute(
        "INSERT INTO clips (kind, content, pinned, created) VALUES (?1, ?2, 0, ?3)",
        params![kind, text, now_ms()],
    );

    // احتفظ بالعدد المحدد في الإعدادات
    prune_clips(&conn);
}

// ───────────────────── الصور ─────────────────────

fn encode_png(img: &image::RgbaImage) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (w, h) = img.dimensions();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), w, h, image::ExtendedColorType::Rgba8)
        .ok()?;
    Some(out)
}

fn thumbnail_data_url(img: &image::RgbaImage) -> Option<String> {
    let (w, h) = img.dimensions();
    let scale = (200.0 / w.max(h) as f32).min(1.0);
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    let thumb = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Triangle);
    let png = encode_png(&thumb)?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

fn store_image(db: &Arc<Mutex<Connection>>, images_dir: &Path, img: &arboard::ImageData) {
    let Some(rgba) = image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.to_vec())
    else {
        return;
    };
    let Some(thumb) = thumbnail_data_url(&rgba) else { return };
    let Some(png) = encode_png(&rgba) else { return };

    let Ok(conn) = db.lock() else { return };

    // تجاهل الصورة نفسها إذا كانت محفوظة مسبقًا (إعادة النسخ ترفعها للأعلى)
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM clips WHERE kind = 'image' AND content = ?1)",
            params![thumb],
            |r| r.get(0),
        )
        .unwrap_or(false);
    if exists {
        let _ = conn.execute(
            "UPDATE clips SET created = ?1 WHERE kind = 'image' AND content = ?2",
            params![now_ms(), thumb],
        );
        return;
    }

    if std::fs::create_dir_all(images_dir).is_err() {
        return;
    }
    if conn
        .execute(
            "INSERT INTO clips (kind, content, pinned, created) VALUES ('image', ?1, 0, ?2)",
            params![thumb, now_ms()],
        )
        .is_err()
    {
        return;
    }

    let id = conn.last_insert_rowid();
    let path = images_dir.join(format!("img-{id}.png"));
    if std::fs::write(&path, png).is_err() {
        let _ = conn.execute("DELETE FROM clips WHERE id = ?1", params![id]);
        return;
    }
    if conn
        .execute(
            "UPDATE clips SET image_path = ?1 WHERE id = ?2",
            params![path.display().to_string(), id],
        )
        .is_err()
    {
        let _ = std::fs::remove_file(&path);
        let _ = conn.execute("DELETE FROM clips WHERE id = ?1", params![id]);
    }

    prune_clips(&conn);

    // حذف الصور اليتيمة (حُذفت صفوفها من السجل)
    if let Ok(entries) = std::fs::read_dir(images_dir) {
        for entry in entries.flatten() {
            let p = entry.path().to_string_lossy().to_string();
            let exists: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM clips WHERE image_path = ?1)",
                    params![p],
                    |r| r.get(0),
                )
                .unwrap_or(true);
            if !exists {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

fn copy_image_to_clipboard(path: &str) -> Result<(), String> {
    let img = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    let raw = img.into_raw();
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;

    let mut last_err = String::new();
    for attempt in 0..7 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(35));
        }
        match clipboard.set_image(arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: (&raw[..]).into(),
        }) {
            Ok(()) => return Ok(()),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn clipboard_watcher(db: Arc<Mutex<Connection>>, images_dir: PathBuf, locked: Arc<Mutex<bool>>) {
    let mut clipboard = match Clipboard::new() {
        Ok(c) => c,
        Err(_) => return,
    };

    // لا نلتقط ما كان في الحافظة قبل التشغيل
    let mut last = clipboard.get_text().ok();
    let mut last_seq = clipboard_sequence();

    loop {
        if locked.lock().map(|g| *g).unwrap_or(false) {
            std::thread::sleep(Duration::from_millis(300));
            continue;
        }
        let seq = clipboard_sequence();
        if seq == last_seq {
            std::thread::sleep(Duration::from_millis(120));
            continue;
        }
        last_seq = seq;

        if let Ok(text) = clipboard.get_text() {
            // تجاهل ما نسخه التطبيق نفسه من سجله (حتى لو كان النص موجودًا مسبقًا)
            let from_app = IGNORE_NEXT
                .lock()
                .map(|mut guard| {
                    let matched = guard
                        .as_ref()
                        .map(|(val, at)| val == &text && at.elapsed() < Duration::from_secs(2))
                        .unwrap_or(false);
                    *guard = None;
                    matched
                })
                .unwrap_or(false);

            if from_app {
                last = Some(text);
            } else if !text.trim().is_empty() && last.as_deref() != Some(text.as_str()) {
                last = Some(text.clone());
                store_clip(&db, &text);
            }
        } else if let Ok(img) = clipboard.get_image() {
            store_image(&db, &images_dir, &img);
            last = None;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_skip_taskbar(true);
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn toggle_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let minimized = window.is_minimized().unwrap_or(false);
        if window.is_visible().unwrap_or(false) && !minimized {
            let _ = window.set_skip_taskbar(true);
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

// ───────────────────── ميزات إضافية ─────────────────────

/// إرسال Ctrl+V إلى النافذة التي كانت في المقدمة.
fn send_paste() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
    }
    const KEYUP: u32 = 2;
    unsafe {
        keybd_event(0x11, 0, 0, 0); // Ctrl down
        keybd_event(0x56, 0, 0, 0); // V down
        keybd_event(0x56, 0, KEYUP, 0);
        keybd_event(0x11, 0, KEYUP, 0);
    }
}

#[tauri::command]
fn paste_now(window: WebviewWindow) {
    let _ = window.hide();
    std::thread::sleep(Duration::from_millis(140));
    send_paste();
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    if let Ok(mut guard) = IGNORE_NEXT.lock() {
        *guard = Some((text.clone(), std::time::Instant::now()));
    }
    let mut clipboard = Clipboard::new().map_err(|e| {
        if let Ok(mut guard) = IGNORE_NEXT.lock() {
            *guard = None;
        }
        e.to_string()
    })?;
    clipboard.set_text(text.as_str()).map_err(|e| {
        if let Ok(mut guard) = IGNORE_NEXT.lock() {
            *guard = None;
        }
        e.to_string()
    })
}

#[tauri::command]
fn set_hotkey(app: tauri::AppHandle, db: State<'_, Db>, hotkey: String) -> Result<(), String> {
    let shortcut = app.global_shortcut();
    let _ = shortcut.unregister_all();

    // إلغاء الكل يزيل أيضًا اختصار اللصق الفوري، فنعيد تسجيله
    let quick = QUICK_HOTKEY.lock().ok().and_then(|g| g.clone());

    if let Err(err) = shortcut.register(hotkey.as_str()) {
        let _ = shortcut.register("ctrl+shift+v");
        if let Some(quick) = quick {
            let _ = shortcut.register(quick.as_str());
        }
        return Err(err.to_string());
    }

    if let Some(quick) = quick {
        let _ = shortcut.register(quick.as_str());
    }

    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('hotkey', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![hotkey],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn set_quick_hotkey(app: tauri::AppHandle, db: State<'_, Db>, hotkey: String) -> Result<(), String> {
    let parsed = hotkey
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .map_err(|e| e.to_string())?;
    let shortcut = app.global_shortcut();

    let old = QUICK_HOTKEY.lock().ok().and_then(|g| g.clone());
    if old.as_deref() != Some(hotkey.as_str()) {
        shortcut.register(hotkey.as_str()).map_err(|e| e.to_string())?;
        if let Some(old) = old {
            let _ = shortcut.unregister(old.as_str());
        }
    }

    if let Ok(mut guard) = QUICK_PASTE_ID.lock() {
        *guard = Some(parsed.id());
    }
    if let Ok(mut guard) = QUICK_HOTKEY.lock() {
        *guard = Some(hotkey.clone());
    }

    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('quick_hotkey', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![hotkey],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ───────────────────── قفل السجل ─────────────────────

fn hash_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"loqta-v1:");
    hasher.update(password.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn hash_with_salt(salt: &str, password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"loqta-v2:");
    hasher.update(salt.as_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// تخزين كلمة المرور مع ملح عشوائي:  salt$hash
fn make_password_record(password: &str) -> String {
    let salt = format!("{:x}{:x}", now_ms(), std::process::id());
    format!("{salt}${}", hash_with_salt(&salt, password))
}

fn verify_password(stored: &str, password: &str) -> bool {
    if stored.is_empty() {
        return true;
    }
    if let Some((salt, _)) = stored.split_once('$') {
        stored == format!("{salt}${}", hash_with_salt(salt, password))
    } else {
        stored == hash_password(password)
    }
}

fn stored_password(conn: &Connection) -> String {
    get_setting(conn, "password_hash", "")
}

#[tauri::command]
fn is_locked(lock: State<'_, LockState>) -> bool {
    lock.0.lock().map(|g| *g).unwrap_or(false)
}

#[tauri::command]
fn has_password(db: State<'_, Db>) -> bool {
    db.0.lock()
        .map(|c| !stored_password(&c).is_empty())
        .unwrap_or(false)
}

#[tauri::command]
fn set_password(db: State<'_, Db>, lock: State<'_, LockState>, password: String) -> Result<(), String> {
    if password.chars().count() < 4 {
        return Err("كلمة المرور قصيرة جدًا".into());
    }
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('password_hash', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![make_password_record(&password)],
    )
    .map_err(|e| e.to_string())?;
    if let Ok(mut l) = lock.0.lock() {
        *l = false;
    }
    Ok(())
}

#[tauri::command]
fn remove_password(db: State<'_, Db>, lock: State<'_, LockState>, password: String) -> bool {
    let conn = match db.0.lock() {
        Ok(c) => c,
        Err(_) => return false,
    };
    let stored = stored_password(&conn);
    if stored.is_empty() {
        return true;
    }
    if !verify_password(&stored, &password) {
        return false;
    }
    let _ = conn.execute("DELETE FROM settings WHERE key = 'password_hash'", []);
    if let Ok(mut l) = lock.0.lock() {
        *l = false;
    }
    true
}

#[tauri::command]
fn unlock(db: State<'_, Db>, lock: State<'_, LockState>, password: String) -> bool {
    let stored = match db.0.lock() {
        Ok(c) => stored_password(&c),
        Err(_) => return false,
    };
    if verify_password(&stored, &password) {
        if let Ok(mut l) = lock.0.lock() {
            *l = false;
        }
        true
    } else {
        false
    }
}

#[tauri::command]
fn lock_now(lock: State<'_, LockState>) {
    if let Ok(mut l) = lock.0.lock() {
        *l = true;
    }
}

// ───────────────────── نسخ احتياطي ─────────────────────

#[derive(Serialize, Deserialize)]
struct BackupClip {
    kind: String,
    content: String,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    created: i64,
}

fn collect_backup(conn: &Connection) -> rusqlite::Result<Vec<BackupClip>> {
    let mut stmt = conn
        .prepare("SELECT kind, content, pinned, created FROM clips WHERE kind != 'image' ORDER BY created")?;
    let rows = stmt.query_map([], |r| {
        Ok(BackupClip {
            kind: r.get(0)?,
            content: r.get(1)?,
            pinned: r.get::<_, i64>(2)? != 0,
            created: r.get(3)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

fn import_items(conn: &Connection, items: Vec<BackupClip>) -> rusqlite::Result<usize> {
    let mut added = 0usize;
    for item in items {
        // الصور لا تنتقل في النسخة الاحتياطية
        if item.kind == "image" {
            continue;
        }
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM clips WHERE content = ?1)",
                params![item.content],
                |r| r.get(0),
            )
            .unwrap_or(true);
        if exists {
            continue;
        }
        let kind = if item.kind.is_empty() {
            classify(&item.content).to_string()
        } else {
            item.kind
        };
        let created = if item.created > 0 { item.created } else { now_ms() };
        conn.execute(
            "INSERT INTO clips (kind, content, pinned, created) VALUES (?1, ?2, ?3, ?4)",
            params![kind, item.content, item.pinned as i64, created],
        )?;
        added += 1;
    }
    prune_clips(conn);
    Ok(added)
}

#[tauri::command]
fn export_history(app: tauri::AppHandle, db: State<'_, Db>) -> Result<String, String> {
    let items = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        collect_backup(&conn).map_err(|e| e.to_string())?
    };

    let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
    let dir = app.path().desktop_dir().map_err(|e| e.to_string())?;
    let path = dir.join(format!("loqta-backup-{}.json", now_ms()));
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn import_history(db: State<'_, Db>, path: String) -> Result<usize, String> {
    let data = std::fs::read_to_string(path.trim()).map_err(|e| e.to_string())?;
    let items: Vec<BackupClip> = serde_json::from_str(&data).map_err(|e| e.to_string())?;
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    import_items(&conn, items).map_err(|e| e.to_string())
}

// ───────────────────── مزامنة اختيارية عبر مجلد Google Drive ─────────────────────

fn sync_path(conn: &Connection) -> Option<PathBuf> {
    let folder = get_setting(conn, "sync_folder", "");
    let folder = folder.trim();
    if folder.is_empty() {
        return None;
    }
    Some(Path::new(folder).join("loqta-sync.json"))
}

/// يدمج مع ملف المزامنة ويكتب الاتحاد (يعمل مع Google Drive / OneDrive / USB).
fn sync_merge(conn: &Connection) -> Result<usize, String> {
    let Some(path) = sync_path(conn) else {
        return Err("لم يُحدَّد مجلد المزامنة".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut remote: Vec<BackupClip> = if path.exists() {
        let data = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut added = 0usize;
    for item in &remote {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM clips WHERE content = ?1)",
                params![item.content],
                |r| r.get(0),
            )
            .unwrap_or(true);
        if exists {
            continue;
        }
        let kind = if item.kind.is_empty() {
            classify(&item.content).to_string()
        } else {
            item.kind.clone()
        };
        let created = if item.created > 0 { item.created } else { now_ms() };
        let _ = conn.execute(
            "INSERT INTO clips (kind, content, pinned, created) VALUES (?1, ?2, ?3, ?4)",
            params![kind, item.content, item.pinned as i64, created],
        );
        added += 1;
    }

    let local: Vec<BackupClip> = {
        let mut stmt = conn
            .prepare("SELECT kind, content, pinned, created FROM clips WHERE kind != 'image' ORDER BY created")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BackupClip {
                    kind: r.get(0)?,
                    content: r.get(1)?,
                    pinned: r.get::<_, i64>(2)? != 0,
                    created: r.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.filter_map(|r| r.ok()).collect()
    };

    let mut seen = std::collections::HashSet::new();
    let union: Vec<BackupClip> = local
        .into_iter()
        .chain(remote.drain(..))
        .filter(|item| seen.insert(item.content.clone()))
        .collect();

    let json = serde_json::to_string(&union).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    prune_clips(conn);
    Ok(added)
}

#[tauri::command]
fn sync_now(db: State<'_, Db>) -> Result<usize, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    sync_merge(&conn)
}

#[tauri::command]
fn find_drive_folder() -> Option<String> {
    let home = std::env::var("USERPROFILE").ok()?;
    let candidates = [
        format!(r"{home}\Google Drive\My Drive"),
        format!(r"{home}\Google Drive"),
        format!(r"{home}\My Drive"),
    ];
    for c in candidates {
        if Path::new(&c).is_dir() {
            return Some(c);
        }
    }
    for letter in 'D'..='Z' {
        let p = format!(r"{letter}:\My Drive");
        if Path::new(&p).is_dir() {
            return Some(p);
        }
    }
    None
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("invalid url".into());
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            operation: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }
    let to_wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let operation = to_wide("open");
    let file = to_wide(&url);
    let result = unsafe {
        ShellExecuteW(
            0,
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result <= 32 {
        return Err("failed to open url".into());
    }
    Ok(())
}

fn paste_last(app: &tauri::AppHandle) {
    let db = app.state::<Db>();
    let id: Option<i64> = db.0.lock().ok().and_then(|conn| {
        conn.query_row(
            "SELECT id FROM clips ORDER BY pinned DESC, created DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .ok()
        .flatten()
    });

    if let Some(id) = id {
        if copy_entry(&db, id).is_ok() {
            std::thread::sleep(Duration::from_millis(60));
            send_paste();
        }
    }
}

#[tauri::command]
fn quick_paste_active() -> bool {
    QUICK_PASTE_ID.lock().map(|g| g.is_some()).unwrap_or(false)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // فتح التطبيق مرة أخرى = إظهار النافذة الموجودة بدل تشغيل نسخة ثانية
            if !args.iter().any(|a| a == "--hidden") {
                show_main(app);
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let is_quick = QUICK_PASTE_ID
                        .lock()
                        .map(|g| *g == Some(shortcut.id()))
                        .unwrap_or(false);
                    if is_quick {
                        paste_last(app);
                    } else {
                        toggle_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;

            let conn = Connection::open(data_dir.join("loqta.db"))?;
            init_db(&conn)?;

            // حالة القفل + مزامنة عند الإقلاع إن كانت مفعّلة
            let locked = Arc::new(Mutex::new(!stored_password(&conn).is_empty()));
            if get_setting(&conn, "sync_enabled", "0") == "1" {
                let _ = sync_merge(&conn);
            }

            // أول تشغيل للنسخة المثبتة: شغّل التطبيق مع الويندوز تلقائيًا
            if !cfg!(debug_assertions) {
                if get_setting(&conn, "autostart_initialized", "0") != "1" {
                    if apply_autostart(true).is_ok() {
                        let _ = conn.execute(
                            "INSERT OR REPLACE INTO settings (key, value) VALUES ('autostart_initialized', '1')",
                            [],
                        );
                    }
                } else if autostart_is_enabled() {
                    // تحديث الأمر ليبدأ مخفيًا عند الإقلاع
                    let _ = apply_autostart(true);
                }
            }

            let db = Arc::new(Mutex::new(conn));
            app.manage(Db(db.clone()));
            app.manage(LockState(locked.clone()));

            let hotkey = db
                .lock()
                .map(|c| get_setting(&c, "hotkey", "ctrl+shift+v"))
                .unwrap_or_else(|_| "ctrl+shift+v".into());

            if app.global_shortcut().register(hotkey.as_str()).is_err() {
                // الاختصار محجوز من تطبيق آخر
                let _ = app.global_shortcut().register("ctrl+shift+v");
                if !std::env::args().any(|arg| arg == "--hidden") {
                    show_main(app.handle());
                }
            }

            // اختصار اللصق الفوري: يلصق آخر عنصر في المكان الذي تكتب فيه
            let quick_hotkey = db
                .lock()
                .map(|c| get_setting(&c, "quick_hotkey", "ctrl+shift+b"))
                .unwrap_or_else(|_| "ctrl+shift+b".into());

            if app.global_shortcut().register(quick_hotkey.as_str()).is_ok() {
                if let Ok(parsed) = quick_hotkey.parse::<tauri_plugin_global_shortcut::Shortcut>() {
                    if let Ok(mut guard) = QUICK_PASTE_ID.lock() {
                        *guard = Some(parsed.id());
                    }
                    if let Ok(mut guard) = QUICK_HOTKEY.lock() {
                        *guard = Some(quick_hotkey);
                    }
                }
            }

            // عند الفتح اليدوي تظهر النافذة، وعند التشغيل مع ويندوز تبقى مخفية
            let start_hidden = std::env::args().any(|arg| arg == "--hidden");
            if !start_hidden {
                show_main(app.handle());
            }

            // أيقونة في منطقة الإشعارات بجانب الواي فاي والبلوتوث
            let show_item = MenuItem::with_id(app, "show", "إظهار لقطة", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "إغلاق نهائي", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("لقطة — حافظتك بلا نهاية")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                });

            // شعار صغير مخصص (64x64 RGBA) واضح بجانب الواي فاي والبلوتوث
            let tray_icon = tauri::image::Image::new(include_bytes!("../icons/tray.rgba"), 64, 64);
            tray = tray.icon(tray_icon);
            tray.build(app)?;

            // زر الإغلاق يخفي التطبيق بدل إنهائه
            if let Some(window) = app.get_webview_window("main") {
                let w = window.clone();
                window.on_window_event(move |event| match event {
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = w.set_skip_taskbar(true);
                        let _ = w.hide();
                    }
                    WindowEvent::Focused(true) => {
                        // عاد من شريط المهام: أعده نافذة عائمة بلا أيقونة مهام مزدوجة
                        let _ = w.set_skip_taskbar(true);
                    }
                    _ => {}
                });
            }

            let images_dir = data_dir.join("images");
            let locked_for_watcher = locked.clone();
            std::thread::spawn(move || clipboard_watcher(db, images_dir, locked_for_watcher));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_clips,
            get_clip,
            copy_clip,
            copy_text,
            paste_now,
            set_hotkey,
            set_quick_hotkey,
            is_locked,
            has_password,
            set_password,
            remove_password,
            unlock,
            lock_now,
            export_history,
            import_history,
            sync_now,
            find_drive_folder,
            open_url,
            quick_paste_active,
            set_pinned,
            delete_clip,
            hide_window,
            start_dragging,
            minimize_window,
            quit_app,
            get_settings,
            set_setting,
            counts,
            stats,
            clear_clips,
            autostart_enabled,
            set_autostart
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_content() {
        assert_eq!(classify("https://example.com/page"), "link");
        assert_eq!(classify("www.example.com"), "link");
        assert_eq!(classify("مرحبًا بالعالم"), "text");
        assert_eq!(classify("fn main() {}"), "code");
        assert_eq!(classify("SELECT * FROM clips;"), "code");
    }

    #[test]
    fn tab_filters_are_exact() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let now = now_ms();

        let items = [
            ("text", "نص عادي", 0),
            ("text", "نص آخر", 0),
            ("link", "https://example.com", 0),
            ("code", "fn main() {}", 0),
            ("image", "data:image/png;base64,xx", 0),
            ("text", "عنصر مثبت", 1),
        ];
        for (i, (kind, content, pinned)) in items.iter().enumerate() {
            conn.execute(
                "INSERT INTO clips (kind, content, pinned, created) VALUES (?1, ?2, ?3, ?4)",
                params![kind, content, pinned, now + i as i64],
            )
            .unwrap();
        }

        let count = |q: &str, f: &str| query_clips(&conn, q, f, "").unwrap().len();

        assert_eq!(count("", "all"), 6, "تبويب الكل");
        assert_eq!(count("", "text"), 3, "تبويب النصوص");
        assert_eq!(count("", "link"), 1, "تبويب الروابط");
        assert_eq!(count("", "code"), 1, "تبويب الأكواد");
        assert_eq!(count("", "image"), 1, "تبويب الصور");
        assert_eq!(count("", "pinned"), 1, "تبويب المثبتة");

        // كل نتيجة تطابق نوع تبويبها فعلًا
        for item in query_clips(&conn, "", "text", "").unwrap() {
            assert_eq!(item.kind, "text");
        }
        for item in query_clips(&conn, "", "image", "").unwrap() {
            assert_eq!(item.kind, "image");
        }
        for item in query_clips(&conn, "", "pinned", "").unwrap() {
            assert!(item.pinned);
        }

        // البحث مع التبويبات ("نص" توجد أيضًا داخل كلمة "عنصر")
        assert_eq!(count("مثبت", "all"), 1);
        assert_eq!(count("نص", "text"), 3);
        assert_eq!(count("example", "link"), 1);
        assert_eq!(count("example", "text"), 0);

        // الرموز الخاصة في البحث لا تتصرّف كبدائل
        assert_eq!(count("%", "all"), 0);
        assert_eq!(count("_", "all"), 0);
    }

    #[test]
    fn backup_roundtrip_handles_both_formats() {
        let src = Connection::open_in_memory().unwrap();
        init_db(&src).unwrap();
        for (kind, content, pinned) in [
            ("text", "مرحبا بالعالم", 0),
            ("link", "https://example.com", 0),
            ("code", "fn x() {}", 1),
        ] {
            src.execute(
                "INSERT INTO clips (kind, content, pinned, created) VALUES (?1, ?2, ?3, ?4)",
                params![kind, content, pinned, now_ms()],
            )
            .unwrap();
        }

        // صيغة التصدير من التطبيق
        let exported = serde_json::to_string(&collect_backup(&src).unwrap()).unwrap();

        let dst = Connection::open_in_memory().unwrap();
        init_db(&dst).unwrap();
        let items: Vec<BackupClip> = serde_json::from_str(&exported).unwrap();
        assert_eq!(import_items(&dst, items).unwrap(), 3, "استيراد النسخة الاحتياطية");

        // الاستيراد مرة أخرى لا يكرر
        let items2: Vec<BackupClip> = serde_json::from_str(&exported).unwrap();
        assert_eq!(import_items(&dst, items2).unwrap(), 0, "لا تكرار");

        // صيغة ملف المزامنة: نفس البنية مع حقول ناقصة
        let sync_json = r#"[{"kind":"text","content":"من جهاز آخر"},{"kind":"image","content":"data:image/png;base64,x"}]"#;
        let sync_items: Vec<BackupClip> = serde_json::from_str(sync_json).unwrap();
        assert_eq!(import_items(&dst, sync_items).unwrap(), 1, "استيراد ملف المزامنة");
    }

    #[test]
    fn password_hashing_roundtrip() {
        let record = make_password_record("my-secret");
        assert!(record.contains('$'), "يجب أن يحتوي ملحًا");
        assert!(verify_password(&record, "my-secret"));
        assert!(!verify_password(&record, "wrong"));
        assert!(verify_password("", "anything"));
        // التوافق مع الصيغة القديمة بلا ملح
        assert!(verify_password(&hash_password("old-pass"), "old-pass"));
    }

    #[test]
    fn detects_secret_like_text() {
        assert!(looks_secret("aB3$xY9!qW2"));
        assert!(looks_secret("ghp_1234567890abcdefABCDEF"));
        assert!(!looks_secret("hello world"));
        assert!(!looks_secret("short"));
        assert!(!looks_secret("جملة عربية عادية بدون رموز"));
        assert!(!looks_secret("a normal sentence with 123 numbers"));
    }
}
