import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import en from "./locales/en.json";
import tr from "./locales/tr.json";
import de from "./locales/de.json";

const savedLang = localStorage.getItem("alluvium-language") || "system";
const systemLang = navigator.language.split("-")[0];
const initialLang = savedLang === "system" ? systemLang : savedLang;

i18n
  .use(initReactI18next)
  .init({
    resources: {
      en: { translation: en },
      tr: { translation: tr },
      de: { translation: de },
    },
    lng: initialLang,
    fallbackLng: "en",
    interpolation: {
      escapeValue: false,
    },
  });

export default i18n;
