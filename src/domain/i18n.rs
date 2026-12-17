use std::{collections::HashMap, sync::OnceLock};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LocaleCode {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "hi")]
    Hi,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "zh-Hans")]
    ZhHans,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "id")]
    Id,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "bn")]
    Bn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleDirection {
    Ltr,
    Rtl,
}

#[derive(Debug, Clone, Copy)]
pub struct LocaleInfo {
    pub code: LocaleCode,
    pub tag: &'static str,
    pub native_name: &'static str,
    pub english_name: &'static str,
    pub direction: LocaleDirection,
}

pub const SUPPORTED_LOCALES: &[LocaleInfo] = &[
    LocaleInfo {
        code: LocaleCode::En,
        tag: "en",
        native_name: "English",
        english_name: "English",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Hi,
        tag: "hi",
        native_name: "हिन्दी",
        english_name: "Hindi",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Es,
        tag: "es",
        native_name: "Español",
        english_name: "Spanish",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::ZhHans,
        tag: "zh-Hans",
        native_name: "简体中文",
        english_name: "Mandarin Chinese",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Ru,
        tag: "ru",
        native_name: "Русский",
        english_name: "Russian",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Ar,
        tag: "ar",
        native_name: "العربية",
        english_name: "Arabic",
        direction: LocaleDirection::Rtl,
    },
    LocaleInfo {
        code: LocaleCode::Fr,
        tag: "fr",
        native_name: "Français",
        english_name: "French",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Pt,
        tag: "pt",
        native_name: "Português",
        english_name: "Portuguese",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::De,
        tag: "de",
        native_name: "Deutsch",
        english_name: "German",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Ja,
        tag: "ja",
        native_name: "日本語",
        english_name: "Japanese",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::It,
        tag: "it",
        native_name: "Italiano",
        english_name: "Italian",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Ko,
        tag: "ko",
        native_name: "한국어",
        english_name: "Korean",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Id,
        tag: "id",
        native_name: "Bahasa Indonesia",
        english_name: "Indonesian",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Tr,
        tag: "tr",
        native_name: "Türkçe",
        english_name: "Turkish",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Vi,
        tag: "vi",
        native_name: "Tiếng Việt",
        english_name: "Vietnamese",
        direction: LocaleDirection::Ltr,
    },
    LocaleInfo {
        code: LocaleCode::Bn,
        tag: "bn",
        native_name: "বাংলা",
        english_name: "Bengali",
        direction: LocaleDirection::Ltr,
    },
];

static BUNDLES: OnceLock<HashMap<LocaleCode, HashMap<String, String>>> = OnceLock::new();

fn bundles() -> &'static HashMap<LocaleCode, HashMap<String, String>> {
    BUNDLES.get_or_init(|| {
        let sources: &[(LocaleCode, &str)] = &[
            (LocaleCode::En, include_str!("../../assets/i18n/en.json")),
            (LocaleCode::Hi, include_str!("../../assets/i18n/hi.json")),
            (LocaleCode::Es, include_str!("../../assets/i18n/es.json")),
            (
                LocaleCode::ZhHans,
                include_str!("../../assets/i18n/zh-Hans.json"),
            ),
            (LocaleCode::Ru, include_str!("../../assets/i18n/ru.json")),
            (LocaleCode::Ar, include_str!("../../assets/i18n/ar.json")),
            (LocaleCode::Fr, include_str!("../../assets/i18n/fr.json")),
            (LocaleCode::Pt, include_str!("../../assets/i18n/pt.json")),
            (LocaleCode::De, include_str!("../../assets/i18n/de.json")),
            (LocaleCode::Ja, include_str!("../../assets/i18n/ja.json")),
            (LocaleCode::It, include_str!("../../assets/i18n/it.json")),
            (LocaleCode::Ko, include_str!("../../assets/i18n/ko.json")),
            (LocaleCode::Id, include_str!("../../assets/i18n/id.json")),
            (LocaleCode::Tr, include_str!("../../assets/i18n/tr.json")),
            (LocaleCode::Vi, include_str!("../../assets/i18n/vi.json")),
            (LocaleCode::Bn, include_str!("../../assets/i18n/bn.json")),
        ];

        sources
            .iter()
            .map(|(code, raw)| {
                let map = serde_json::from_str::<HashMap<String, String>>(raw)
                    .expect("bundled i18n JSON is valid");
                (*code, map)
            })
            .collect()
    })
}

pub fn locale_info(code: LocaleCode) -> &'static LocaleInfo {
    SUPPORTED_LOCALES
        .iter()
        .find(|info| info.code == code)
        .unwrap_or(&SUPPORTED_LOCALES[0])
}

pub fn resolve_locale(locale: Option<&str>) -> LocaleCode {
    let Some(raw) = locale else {
        return LocaleCode::En;
    };
    let normalized = raw.trim().replace('_', "-");
    if normalized.is_empty() {
        return LocaleCode::En;
    }

    let lower = normalized.to_ascii_lowercase();
    if lower.starts_with("zh") {
        return LocaleCode::ZhHans;
    }

    let base = lower.split('-').next().unwrap_or("");
    SUPPORTED_LOCALES
        .iter()
        .find(|info| info.tag.eq_ignore_ascii_case(base))
        .map(|info| info.code)
        .unwrap_or(LocaleCode::En)
}

pub fn detect_preferred_locale() -> LocaleCode {
    for env_key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(env_key) {
            let trimmed = value.split('.').next().unwrap_or(&value);
            let resolved = resolve_locale(Some(trimmed));
            if resolved != LocaleCode::En || trimmed.to_ascii_lowercase().starts_with("en") {
                return resolved;
            }
        }
    }
    LocaleCode::En
}

pub fn translate(locale: LocaleCode, key: &str) -> String {
    let map = bundles();
    if let Some(value) = map.get(&locale).and_then(|messages| messages.get(key)) {
        return value.clone();
    }
    if let Some(value) = map
        .get(&LocaleCode::En)
        .and_then(|messages| messages.get(key))
    {
        return value.clone();
    }
    key.to_string()
}

pub fn translate_with(locale: LocaleCode, key: &str, vars: &[(&str, &str)]) -> String {
    let mut message = translate(locale, key);
    for (name, value) in vars {
        message = message.replace(&format!("{{{name}}}"), value);
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_locales_and_chinese_variants() {
        assert_eq!(resolve_locale(Some("zh_CN")), LocaleCode::ZhHans);
        assert_eq!(resolve_locale(Some("pt-BR")), LocaleCode::Pt);
        assert_eq!(resolve_locale(Some("xx-YY")), LocaleCode::En);
    }

    #[test]
    fn translates_and_falls_back_to_english() {
        assert_eq!(translate(LocaleCode::Hi, "nav.overview"), "सारांश");
        assert_eq!(translate(LocaleCode::En, "nav.overview"), "Overview");
        assert_eq!(locale_info(LocaleCode::Ar).direction, LocaleDirection::Rtl);
    }
}
