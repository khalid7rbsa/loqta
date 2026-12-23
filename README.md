<div align="center">

<img src="ui/assets/icon.png" width="110" alt="Loqta" />

# لقطة · Loqta

**تطبيق ويندوز يحفظ كل نص تنسخه** · The Windows app that saves every text you copy · 🦀 Built with Rust.

[العربية](#العربية) · [English](#english)

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-22c55e)

</div>

---

# العربية

**لقطة** حافظة النصوص التي تمنيتها دائمًا على **ويندوز 10 و11**: تعمل مثل **حافظة سامسونج للنصوص** في هواتف جالاكسي، لكن على حاسوبك.

كل نص تنسخه — بـ `Ctrl+C` أو «نسخ» من كلك يمين — يُحفظ تلقائيًا في حافظتك ويبقى فيها: تبحث فيه، تثبّت المهم، تحذف ما لا تريده، وتلصقه باختصار واحد. لا يضيع شيء، ولا يخرج شيء من جهازك.

## الميزات

| | |
|---|---|
| 🔒 **خصوصية كاملة** | كل شيء محلي في SQLite — لا سحابة، لا حساب، لا تتبّع |
| ⚡ **خفيف وسريع** | مكتوب بلغة **Rust** وإطار Tauri: المثبّت أقل من 2MB، ذاكرة قليلة، واستهلاك معالج شبه معدوم في الخلفية |
| 📝 **نصوص وروابط وأكواد** | تصنيف تلقائي لكل ما تنسخه |
| 🖼️ **صور** | يلتقط الصور ويعرضها مصغّرة، ويفتحها بالحجم الكامل ويعيد نسخها |
| ⚡ **اختصاران** | `Ctrl+Shift+V` لفتح السجل · `Ctrl+Shift+B` للصق الفوري |
| 🔎 **بحث فوري** | بحث متعدد الكلمات + نطاق زمني (اليوم / ٧ أيام / ٣٠ يومًا) |
| 🎨 **ثلاثة مظاهر** | داكن (افتراضي) · فاتح · غروب · وتلقائي حسب النظام |
| 🔐 **قفل بكلمة مرور** | شاشة قفل وإيقاف الالتقاط أثناء القفل |
| ☁️ **مزامنة اختيارية** | عبر مجلد Google Drive لسطح المكتب |
| 🧠 **تحويلات ذكية** | JSON · Base64 · URL · حالة الأحرف |
| 📌 **تثبيت وحذف** | ثبّت المهم وابقِه في الأعلى دائمًا |

## لقطات

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/ar-main.png" width="340" alt="الواجهة العربية" /><br /><sub>الواجهة الرئيسية</sub></td>
    <td align="center"><img src="docs/screenshots/ar-settings.png" width="340" alt="الإعدادات العربية" /><br /><sub>الإعدادات</sub></td>
  </tr>
</table>

## التثبيت

1. نزّل المثبّت `Loqta_x64-setup.exe` من [صفحة الإصدارات](https://github.com/khalid7rbsa/loqta/releases).
2. شغّله. إن ظهر تحذير SmartScreen (لأن الملف غير موقّع رقميًا): **More info** ثم **Run anyway**.
3. من أي مكان في ويندوز اضغط **`Ctrl+Shift+V`**.

> التثبيت للمستخدم الحالي فقط، دون الحاجة إلى صلاحيات المدير.

## الاختصارات

| الاختصار | الوظيفة |
|---|---|
| `Ctrl + Shift + V` | إظهار / إخفاء السجل |
| `Ctrl + Shift + B` | لصق آخر عنصر فورًا في مكان الكتابة |
| `↑ ↓ ← →` | التنقل بين البطاقات |
| `Enter` | نسخ البطاقة المختارة (أو لصقها مباشرة إن فُعّل اللصق المباشر) |
| `Space` | عرض النص الكامل |
| `Ctrl + P` | تثبيت / إلغاء تثبيت |
| `Del` | حذف |
| `/` | الانتقال إلى البحث |
| `Esc` | مسح البحث أو إخفاء النافذة |

## أين تُحفظ البيانات؟

```
%APPDATA%\com.loqta.app\loqta.db     ← السجل والإعدادات
%APPDATA%\com.loqta.app\images\      ← الصور الكاملة
```

لا شيء يخرج من جهازك إلا إذا فعّلت المزامنة مع مجلد Google Drive الذي تختاره.

## الأمان

- **مفتوح المصدر بالكامل** — يمكنك مراجعة كل سطر قبل تشغيله.
- **لا يجمع بياناتك ولا يرسلها إلى أي خادم**، ويعمل دون اتصال بالإنترنت.
- كل شيء محلي في SQLite، ويمكنك حذفه في أي وقت بزر واحد.
- المثبّت غير موقّع رقميًا بعد، لذا إن ظهر تحذير SmartScreen فيمكنك **فحص الملف بنفسك** على [VirusTotal](https://www.virustotal.com) قبل تشغيله — موقع فحص مجمع لأكثر من 70 محرك مكافحة فيروسات.

## البناء من المصدر

```powershell
git clone https://github.com/khalid7rbsa/loqta.git
cd loqta
cargo run                          # تشغيل للتطوير
npx @tauri-apps/cli build           # إنشاء المثبّت
```

المتطلبات: Rust + MSVC Build Tools + WebView2 (موجود في ويندوز 10/11 حديث).

---

# English

**Loqta** is the text clipboard you always wished Windows had (**Windows 10/11**): it works like **Samsung's clipboard** on Galaxy phones, but on your PC.

Every text you copy — with `Ctrl+C` or right-click → Copy — is saved automatically: search it, pin what matters, delete what you don't, and paste it with one shortcut. Nothing gets lost, and nothing leaves your device.

## Features

| | |
|---|---|
| 🔒 **Fully private** | Everything stays local in SQLite — no cloud, no account, no tracking |
| ⚡ **Lightweight & fast** | Written in **Rust** with Tauri: under 2 MB installer, low memory, near-zero CPU in the background |
| 📝 **Text, links & code** | Automatic classification of everything you copy |
| 🖼️ **Images** | Captures images, shows thumbnails, opens them full-size and copies them back |
| ⚡ **Two shortcuts** | `Ctrl+Shift+V` opens the history · `Ctrl+Shift+B` pastes instantly |
| 🔎 **Instant search** | Multi-word search + time range (today / 7 days / 30 days) |
| 🎨 **Three themes** | Dark (default) · Light · Sunset · Auto (follows the system) |
| 🔐 **Password lock** | Lock screen that also pauses capture while locked |
| ☁️ **Optional sync** | Through your Google Drive desktop folder |
| 🧠 **Smart transforms** | JSON · Base64 · URL · letter case |
| 📌 **Pin & delete** | Keep what matters on top |

## Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/en-main.png" width="340" alt="English UI" /><br /><sub>Main window</sub></td>
    <td align="center"><img src="docs/screenshots/en-settings.png" width="340" alt="English settings" /><br /><sub>Settings</sub></td>
  </tr>
</table>

## Install

1. Download `Loqta_x64-setup.exe` from the [Releases page](https://github.com/khalid7rbsa/loqta/releases).
2. Run it. If SmartScreen warns you (the file is not code-signed): **More info** → **Run anyway**.
3. Press **`Ctrl+Shift+V`** anywhere in Windows.

> Installs for the current user only, no administrator rights required.

## Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl + Shift + V` | Show / hide the history |
| `Ctrl + Shift + B` | Paste the latest item instantly where you type |
| `↑ ↓ ← →` | Move between cards |
| `Enter` | Copy the selected card (or paste directly if direct paste is on) |
| `Space` | View the full text |
| `Ctrl + P` | Pin / unpin |
| `Del` | Delete |
| `/` | Focus search |
| `Esc` | Clear search or hide the window |

## Where is my data?

```
%APPDATA%\com.loqta.app\loqta.db     ← history and settings
%APPDATA%\com.loqta.app\images\      ← full-size images
```

Nothing leaves your device unless you enable sync with a Google Drive folder you choose.

## Security

- **Fully open source** — you can review every line before running it.
- **It collects nothing and sends nothing to any server**, and works fully offline.
- Everything is local in SQLite and can be deleted at any time with one button.
- The installer is not code-signed yet, so if SmartScreen warns you, you can **scan the file yourself** on [VirusTotal](https://www.virustotal.com) before running it — a multi-engine scan with 70+ antivirus engines.

## Build from source

```powershell
git clone https://github.com/khalid7rbsa/loqta.git
cd loqta
cargo run                          # development
npx @tauri-apps/cli build           # create the installer
```

Requirements: Rust + MSVC Build Tools + WebView2 (included with modern Windows 10/11).

---

---

## التنزيلات · Downloads

| الملف · File | الوصف · Description | الحجم · Size | الرابط · Link |
|---|---|---|---|
| `Loqta_0.5.0_x64-setup.exe` | مثبّت ويندوز 10/11 (64-bit) · Windows installer | 1.82 MB | [تنزيل · Download](https://github.com/khalid7rbsa/loqta/releases/latest/download/Loqta_0.5.0_x64-setup.exe) |
| الكود المصدري · Source code | المشروع كاملًا · Full project | — | [GitHub](https://github.com/khalid7rbsa/loqta) |
| ملاحظات الإصدار · Release notes | الميزات والتغييرات · Features and changes | — | [v0.5.0](https://github.com/khalid7rbsa/loqta/releases/tag/v0.5.0) |
| فحص الأمان · Security scan | افحص الملف قبل التشغيل · Scan the file before running | — | [VirusTotal](https://www.virustotal.com) |

> **المتطلبات · Requirements:** ويندوز 10/11 (64-bit) · WebView2 · ~5 MB فقط من المساحة.

<div align="center">

**MIT © [khalid7rbsa](mailto:khalid7rb04@gmail.com)**

</div>
