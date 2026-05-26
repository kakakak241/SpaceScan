import i18n from "./i18n/index.ts";

const en = i18n.getResourceBundle("en", "translation") ?? {};
const ru = i18n.getResourceBundle("ru", "translation") ?? {};

function keys(obj: Record<string, unknown>, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([k, v]) => {
    const p = prefix ? `${prefix}.${k}` : k;
    if (v && typeof v === "object") return keys(v as Record<string, unknown>, p);
    return [p];
  });
}

const enKeys = new Set(keys(en));
const ruKeys = new Set(keys(ru));
const missingRu = [...enKeys].filter((k) => !ruKeys.has(k));
const missingEn = [...ruKeys].filter((k) => !enKeys.has(k));

if (missingRu.length || missingEn.length) {
  console.error("Missing RU:", missingRu);
  console.error("Missing EN:", missingEn);
  process.exit(1);
}
console.log("i18n keys OK:", enKeys.size);
