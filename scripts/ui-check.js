// فحص ثابت للواجهة: معرفات العناصر، تكرار المعرفات، ومفاتيح الترجمة
const fs = require("fs");
const path = require("path");

const root = path.join(__dirname, "..");
const html = fs.readFileSync(path.join(root, "ui", "index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "ui", "app.js"), "utf8");

const problems = [];
const notes = [];

/* ── معرفات العناصر ── */
const htmlIds = [...html.matchAll(/id="([^"]+)"/g)].map((m) => m[1]);
const htmlIdSet = new Set(htmlIds);

const jsIds = [...js.matchAll(/\$\("#([a-zA-Z0-9_-]+)"\)/g)].map((m) => m[1]);
for (const id of new Set(jsIds)) {
  if (!htmlIdSet.has(id)) problems.push(`عنصر يُستخدم في JS وغير موجود في HTML: #${id}`);
}

const seen = new Set();
for (const id of htmlIds) {
  if (seen.has(id)) problems.push(`معرّف مكرر في HTML: #${id}`);
  seen.add(id);
}

/* ── قواميس الترجمة ── */
function extractObject(source, startMarker) {
  const start = source.indexOf(startMarker);
  if (start < 0) return null;
  let i = source.indexOf("{", start);
  let depth = 0;
  for (let j = i; j < source.length; j++) {
    const c = source[j];
    if (c === "{") depth++;
    else if (c === "}") {
      depth--;
      if (depth === 0) return source.slice(i, j + 1);
    }
  }
  return null;
}

const literal = extractObject(js, "const I18N =");
let I18N = null;
try {
  I18N = new Function("return " + literal + ";")();
} catch (err) {
  problems.push(`تعذّر تحليل قاموس I18N: ${err.message}`);
}

if (I18N) {
  const resolve = (obj, key) => key.split(".").reduce((o, k) => (o == null ? o : o[k]), obj);

  const i18nKeys = [...new Set([...html.matchAll(/data-i18n="([^"]+)"/g)].map((m) => m[1]))];
  for (const key of i18nKeys) {
    for (const lang of ["ar", "en"]) {
      if (resolve(I18N[lang], key) === undefined) problems.push(`مفتاح ${key} ناقص في ${lang}`);
    }
  }

  const used = [...new Set([...js.matchAll(/\bt\.([a-zA-Z][a-zA-Z0-9_]*)/g)].map((m) => m[1]))];
  for (const key of used) {
    for (const lang of ["ar", "en"]) {
      if (resolve(I18N[lang], key) === undefined) problems.push(`t.${key} ناقص في ${lang}`);
    }
  }

  notes.push(`مفاتيح HTML: ${i18nKeys.length} · مسارات t.*: ${used.length}`);
}

/* ── النتيجة ── */
if (problems.length) {
  console.log("PROBLEMS:");
  problems.forEach((p) => console.log(" - " + p));
  process.exit(1);
} else {
  console.log("UI CHECK OK");
  notes.forEach((n) => console.log(" - " + n));
}
