use serde_json::Value;

const EN_JSON: &str = include_str!("../locales/en.json");
const TR_JSON: &str = include_str!("../locales/tr.json");
const DE_JSON: &str = include_str!("../locales/de.json");
const ES_JSON: &str = include_str!("../locales/es.json");
const FR_JSON: &str = include_str!("../locales/fr.json");
const IT_JSON: &str = include_str!("../locales/it.json");
const JA_JSON: &str = include_str!("../locales/ja.json");
const KO_JSON: &str = include_str!("../locales/ko.json");
const PL_JSON: &str = include_str!("../locales/pl.json");
const PT_JSON: &str = include_str!("../locales/pt.json");
const RU_JSON: &str = include_str!("../locales/ru.json");
const ZH_JSON: &str = include_str!("../locales/zh.json");

pub const SUPPORTED_LANGUAGES: &[(&str, &str)] = &[
    ("system", "System Default"),
    ("en", "English"),
    ("tr", "Türkçe"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("pl", "Polski"),
    ("pt", "Português"),
    ("ru", "Русский"),
    ("zh", "中文"),
];

pub struct I18n {
    en: Value,
    active: Option<Value>,
    lang_code: String,
}

impl I18n {
    pub fn new(pref: &str) -> Self {
        let en: Value = serde_json::from_str(EN_JSON).unwrap_or(Value::Null);
        let mut instance = Self {
            en,
            active: None,
            lang_code: "en".to_string(),
        };
        instance.set_language(pref);
        instance
    }

    pub fn set_language(&mut self, pref: &str) {
        let resolved = resolve_lang_code(pref);
        if resolved == self.lang_code && (resolved == "en" || self.active.is_some()) {
            return;
        }
        self.lang_code = resolved.to_string();
        self.active = match resolved {
            "tr" => serde_json::from_str(TR_JSON).ok(),
            "de" => serde_json::from_str(DE_JSON).ok(),
            "es" => serde_json::from_str(ES_JSON).ok(),
            "fr" => serde_json::from_str(FR_JSON).ok(),
            "it" => serde_json::from_str(IT_JSON).ok(),
            "ja" => serde_json::from_str(JA_JSON).ok(),
            "ko" => serde_json::from_str(KO_JSON).ok(),
            "pl" => serde_json::from_str(PL_JSON).ok(),
            "pt" => serde_json::from_str(PT_JSON).ok(),
            "ru" => serde_json::from_str(RU_JSON).ok(),
            "zh" => serde_json::from_str(ZH_JSON).ok(),
            _ => None,
        };
    }

    pub fn t(&self, key: &str) -> String {
        if let Some(ref active) = self.active {
            if let Some(s) = lookup(active, key) {
                return s.to_string();
            }
        }
        if let Some(s) = lookup(&self.en, key) {
            return s.to_string();
        }
        key.rsplit('.').next().unwrap_or(key).to_string()
    }

    pub fn t_fmt(&self, key: &str, vars: &[(&str, &str)]) -> String {
        let mut text = self.t(key);
        for (name, val) in vars {
            text = text.replace(&format!("{{{{{}}}}}", name), val);
        }
        text
    }
}

fn lookup<'a>(root: &'a Value, key: &str) -> Option<&'a str> {
    let mut cur = root;
    for part in key.split('.') {
        cur = cur.get(part)?;
    }
    cur.as_str()
}

fn resolve_lang_code(pref: &str) -> &'static str {
    let raw = if pref.is_empty() || pref.eq_ignore_ascii_case("system") {
        std::env::var("LC_ALL")
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| std::env::var("LC_MESSAGES").ok().filter(|v| !v.is_empty()))
            .or_else(|| std::env::var("LANG").ok().filter(|v| !v.is_empty()))
            .unwrap_or_else(|| "en".to_string())
    } else {
        pref.to_string()
    };

    let prefix = raw
        .split(['_', '-', '.'])
        .next()
        .unwrap_or("en")
        .to_ascii_lowercase();

    match prefix.as_str() {
        "tr" => "tr",
        "de" => "de",
        "es" => "es",
        "fr" => "fr",
        "it" => "it",
        "ja" => "ja",
        "ko" => "ko",
        "pl" => "pl",
        "pt" => "pt",
        "ru" => "ru",
        "zh" => "zh",
        _ => "en",
    }
}
