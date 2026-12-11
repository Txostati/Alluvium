import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./locales/en.json";

const LOCALE_LOADERS: Record<string, () => Promise<{ default: Record<string, unknown> }>> = {
  tr: () => import("./locales/tr.json"),
  de: () => import("./locales/de.json"),
  es: () => import("./locales/es.json"),
  fr: () => import("./locales/fr.json"),
  it: () => import("./locales/it.json"),
  ja: () => import("./locales/ja.json"),
  ko: () => import("./locales/ko.json"),
  pl: () => import("./locales/pl.json"),
  pt: () => import("./locales/pt.json"),
  ru: () => import("./locales/ru.json"),
  zh: () => import("./locales/zh.json"),
};

function resolveLang(lang: string): string {
  const code = lang === "system" ? navigator.language.split("-")[0] : lang;
  return code === "en" || code in LOCALE_LOADERS ? code : "en";
}

i18n.use(initReactI18next).init({
  resources: {
    en: { translation: en },
  },
  lng: "en",
  fallbackLng: "en",
  interpolation: {
    escapeValue: false,
  },
});

export async function setAppLanguage(lang: string): Promise<void> {
  const target = resolveLang(lang);
  if (target !== "en" && !i18n.hasResourceBundle(target, "translation")) {
    const loader = LOCALE_LOADERS[target];
    if (loader) {
      const mod = await loader();
      i18n.addResourceBundle(target, "translation", mod.default, true, true);
    }
  }
  if (i18n.language !== target) {
    await i18n.changeLanguage(target);
  }
}

const savedLang = localStorage.getItem("alluvium-language") || "system";
void setAppLanguage(savedLang);

export default i18n;
