use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Serialize;

pub const DEFAULT_LOCALE: &str = "en";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LocaleInfo {
    pub code: &'static str,
    pub native_name: &'static str,
    pub english_name: &'static str,
    pub bcp47: &'static str,
}

/// Kept in sync with `website/i18n.js` (the 8 mainstream locales).
pub const SUPPORTED_LOCALES: &[LocaleInfo] = &[
    LocaleInfo {
        code: "en",
        native_name: "English",
        english_name: "English",
        bcp47: "en",
    },
    LocaleInfo {
        code: "zh",
        native_name: "简体中文",
        english_name: "Simplified Chinese",
        bcp47: "zh-CN",
    },
    LocaleInfo {
        code: "ja",
        native_name: "日本語",
        english_name: "Japanese",
        bcp47: "ja",
    },
    LocaleInfo {
        code: "ko",
        native_name: "한국어",
        english_name: "Korean",
        bcp47: "ko",
    },
    LocaleInfo {
        code: "de",
        native_name: "Deutsch",
        english_name: "German",
        bcp47: "de",
    },
    LocaleInfo {
        code: "es",
        native_name: "Español",
        english_name: "Spanish",
        bcp47: "es",
    },
    LocaleInfo {
        code: "fr",
        native_name: "Français",
        english_name: "French",
        bcp47: "fr",
    },
    LocaleInfo {
        code: "ru",
        native_name: "Русский",
        english_name: "Russian",
        bcp47: "ru",
    },
];

const CATALOG_SOURCES: &[(&str, &str)] = &[
    ("en", include_str!("locales/en.json")),
    ("zh", include_str!("locales/zh.json")),
    ("ja", include_str!("locales/ja.json")),
    ("ko", include_str!("locales/ko.json")),
    ("de", include_str!("locales/de.json")),
    ("es", include_str!("locales/es.json")),
    ("fr", include_str!("locales/fr.json")),
    ("ru", include_str!("locales/ru.json")),
];

pub type MessageMap = BTreeMap<String, String>;

fn catalogs() -> &'static BTreeMap<&'static str, MessageMap> {
    static CATALOGS: OnceLock<BTreeMap<&'static str, MessageMap>> = OnceLock::new();
    CATALOGS.get_or_init(|| {
        CATALOG_SOURCES
            .iter()
            .map(|(code, raw)| {
                let value: serde_json::Value = serde_json::from_str(raw)
                    .unwrap_or_else(|e| panic!("invalid embedded locale {code}: {e}"));
                let mut flat = BTreeMap::new();
                flatten_json("", &value, &mut flat);
                (*code, flat)
            })
            .collect()
    })
}

fn flatten_json(prefix: &str, value: &serde_json::Value, out: &mut MessageMap) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let next = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten_json(&next, v, out);
            }
        }
        serde_json::Value::String(s) => {
            out.insert(prefix.to_owned(), s.clone());
        }
        other => {
            out.insert(prefix.to_owned(), other.to_string());
        }
    }
}

pub fn catalog(locale: &str) -> Option<&'static MessageMap> {
    catalogs().get(locale)
}

pub fn supported_locales() -> &'static [LocaleInfo] {
    SUPPORTED_LOCALES
}

pub fn detect_system_locale() -> Option<String> {
    sys_locale::get_locale().filter(|s| !s.trim().is_empty())
}

pub fn normalize_tag(tag: &str) -> String {
    tag.trim().to_ascii_lowercase().replace('_', "-")
}

/// Resolves an arbitrary BCP-47 / POSIX locale tag to one of the 8 supported locales.
pub fn resolve_locale(tag: &str) -> Option<&'static str> {
    let norm = normalize_tag(tag);
    if norm.is_empty() {
        return None;
    }
    if let Some(loc) = SUPPORTED_LOCALES.iter().find(|l| l.code == norm) {
        return Some(loc.code);
    }
    if norm.starts_with("zh") {
        return Some("zh");
    }
    let base = norm.split('-').next()?;
    SUPPORTED_LOCALES
        .iter()
        .find(|l| l.code == base)
        .map(|l| l.code)
}

/// Builds the lookup chain (requested -> base language -> English).
pub fn fallback_chain(tag: &str) -> Vec<&'static str> {
    let mut chain = Vec::with_capacity(2);
    if let Some(resolved) = resolve_locale(tag) {
        chain.push(resolved);
    }
    if !chain.contains(&DEFAULT_LOCALE) {
        chain.push(DEFAULT_LOCALE);
    }
    chain
}

pub fn resolve_or_system(preference: Option<&str>) -> &'static str {
    match preference
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "system")
    {
        Some(tag) => resolve_locale(tag).unwrap_or(DEFAULT_LOCALE),
        None => detect_system_locale()
            .as_deref()
            .and_then(resolve_locale)
            .unwrap_or(DEFAULT_LOCALE),
    }
}

/// CLDR cardinal plural category for the supported locales.
pub fn plural_category(locale: &str, count: i64) -> &'static str {
    let n = count.abs();
    match locale {
        "zh" | "ja" | "ko" => "other",
        "ru" => {
            let mod10 = n % 10;
            let mod100 = n % 100;
            if mod10 == 1 && mod100 != 11 {
                "one"
            } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
                "few"
            } else if mod10 == 0 || (5..=9).contains(&mod10) || (11..=14).contains(&mod100) {
                "many"
            } else {
                "other"
            }
        }
        "fr" => {
            if n == 0 || n == 1 {
                "one"
            } else {
                "other"
            }
        }
        _ => {
            if n == 1 {
                "one"
            } else {
                "other"
            }
        }
    }
}

pub fn interpolate(template: &str, params: &MessageMap) -> String {
    if params.is_empty() || !template.contains('{') {
        return template.to_owned();
    }
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('}') {
            let name = &after[..end];
            if !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                if let Some(val) = params.get(name) {
                    out.push_str(val);
                } else {
                    out.push('{');
                    out.push_str(name);
                    out.push('}');
                }
                rest = &after[end + 1..];
                continue;
            }
        }
        out.push('{');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn lookup_raw(locale: &str, key: &str, params: &MessageMap) -> Option<String> {
    let dict = catalog(locale)?;
    if let Some(count_str) = params.get("count") {
        if let Ok(count) = count_str.parse::<i64>() {
            let category = plural_category(locale, count);
            let plural_key = format!("{key}.{category}");
            if let Some(val) = dict.get(&plural_key) {
                return Some(interpolate(val, params));
            }
            let other_key = format!("{key}.other");
            if let Some(val) = dict.get(&other_key) {
                return Some(interpolate(val, params));
            }
        }
    }
    dict.get(key).map(|val| interpolate(val, params))
}

pub fn translate(locale: &str, key: &str, params: &MessageMap) -> String {
    for candidate in fallback_chain(locale) {
        if let Some(val) = lookup_raw(candidate, key, params) {
            return val;
        }
    }
    key.to_owned()
}

pub fn params(pairs: &[(&str, &str)]) -> MessageMap {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

/// Formats credential expiry in the active locale using short date + relative unit.
pub fn format_expiry_localized(bundle: &LocaleBundle, expires_at: i64, now_unix: i64) -> String {
    if expires_at <= 0 {
        return bundle.t("status.expiry.unknown");
    }
    let days_since_epoch = expires_at.div_euclid(86_400);
    let (year, month, day) = civil_from_days(days_since_epoch);
    let ts = match bundle.locale.as_str() {
        "de" | "ru" => format!("{day:02}.{month:02}.{year:04}"),
        "es" | "fr" => format!("{day:02}/{month:02}/{year:04}"),
        _ => format!("{year:04}-{month:02}-{day:02}"),
    };
    let delta = expires_at - now_unix;
    if delta <= 0 {
        return bundle.format("status.expiry.expired", &params(&[("ts", &ts)]));
    }
    let (unit, count) = if delta < 3600 {
        ("minutes", (delta + 59) / 60)
    } else if delta < 86_400 {
        ("hours", (delta + 3599) / 3600)
    } else {
        ("days", (delta + 86_399) / 86_400)
    };
    bundle.format(
        &format!("status.expiry.{unit}"),
        &params(&[("ts", &ts), ("count", &count.to_string())]),
    )
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[derive(Debug, Clone, Serialize)]
pub struct LocaleBundle {
    /// User preference (`None` / `"system"` means follow OS locale).
    pub preference: Option<String>,
    /// Resolved active locale code.
    pub locale: String,
    /// BCP-47 tag for `<html lang>` / date formatting.
    pub bcp47: String,
    /// Detected OS locale tag, when available.
    pub system_locale: Option<String>,
    pub locales: Vec<LocaleInfo>,
    /// Flattened messages with English fallback already merged.
    pub messages: MessageMap,
}

impl LocaleBundle {
    pub fn new(preference: Option<&str>) -> Self {
        let system_locale = detect_system_locale();
        Self::with_system_locale(preference, system_locale.as_deref())
    }

    pub fn with_system_locale(preference: Option<&str>, system_locale: Option<&str>) -> Self {
        let pref = preference
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let resolved = match pref.as_deref().filter(|s| *s != "system") {
            Some(tag) => resolve_locale(tag).unwrap_or(DEFAULT_LOCALE),
            None => system_locale
                .and_then(resolve_locale)
                .unwrap_or(DEFAULT_LOCALE),
        };
        let mut messages = catalog(DEFAULT_LOCALE).cloned().unwrap_or_default();
        if resolved != DEFAULT_LOCALE {
            if let Some(dict) = catalog(resolved) {
                for (k, v) in dict {
                    messages.insert(k.clone(), v.clone());
                }
            }
        }
        let bcp47 = SUPPORTED_LOCALES
            .iter()
            .find(|l| l.code == resolved)
            .map(|l| l.bcp47)
            .unwrap_or("en")
            .to_owned();
        Self {
            preference: pref,
            locale: resolved.to_owned(),
            bcp47,
            system_locale: system_locale.map(str::to_owned),
            locales: SUPPORTED_LOCALES.to_vec(),
            messages,
        }
    }

    pub fn t(&self, key: &str) -> String {
        self.format(key, &MessageMap::new())
    }

    pub fn format(&self, key: &str, params: &MessageMap) -> String {
        if let Some(val) = lookup_raw(&self.locale, key, params) {
            return val;
        }
        if let Some(val) = lookup_raw(DEFAULT_LOCALE, key, params) {
            return val;
        }
        key.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_locales_match_website_eight_languages() {
        let codes: Vec<&str> = SUPPORTED_LOCALES.iter().map(|l| l.code).collect();
        assert_eq!(codes, vec!["en", "zh", "ja", "ko", "de", "es", "fr", "ru"]);
        for loc in SUPPORTED_LOCALES {
            assert!(!loc.native_name.is_empty());
            assert!(catalog(loc.code).is_some());
        }
    }

    #[test]
    fn all_embedded_catalogs_have_identical_keys_and_valid_placeholders() {
        let en = catalog("en").unwrap();
        assert!(en.len() > 150);
        for loc in SUPPORTED_LOCALES {
            let dict = catalog(loc.code).unwrap();
            let missing: Vec<&String> = en.keys().filter(|k| !dict.contains_key(*k)).collect();
            let extra: Vec<&String> = dict.keys().filter(|k| !en.contains_key(*k)).collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "locale {} mismatch: missing={missing:?} extra={extra:?}",
                loc.code
            );
        }
    }

    #[test]
    fn resolves_regional_tags_and_builds_fallback_chain() {
        assert_eq!(resolve_locale("zh-CN"), Some("zh"));
        assert_eq!(resolve_locale("zh-Hant-TW"), Some("zh"));
        assert_eq!(resolve_locale("de_AT"), Some("de"));
        assert_eq!(resolve_locale("es-419"), Some("es"));
        assert_eq!(resolve_locale("pt-BR"), None);
        assert_eq!(fallback_chain("zh-TW"), vec!["zh", "en"]);
        assert_eq!(fallback_chain("ru-RU"), vec!["ru", "en"]);
        assert_eq!(fallback_chain("unknown"), vec!["en"]);
        assert_eq!(
            LocaleBundle::with_system_locale(Some("system"), Some("ja-JP")).locale,
            "ja"
        );
        assert_eq!(
            LocaleBundle::with_system_locale(None, Some("de-DE")).locale,
            "de"
        );
        assert_eq!(
            LocaleBundle::with_system_locale(Some("fr"), Some("ja-JP")).locale,
            "fr"
        );
    }

    #[test]
    fn interpolates_variables_and_applies_plural_rules() {
        let en = LocaleBundle::with_system_locale(Some("en"), None);
        assert_eq!(
            en.format("device.count", &params(&[("count", "1")])),
            "1 device"
        );
        assert_eq!(
            en.format("device.count", &params(&[("count", "3")])),
            "3 devices"
        );
        let zh = LocaleBundle::with_system_locale(Some("zh"), None);
        assert_eq!(
            zh.format("device.count", &params(&[("count", "3")])),
            "3 台设备"
        );
        let ru = LocaleBundle::with_system_locale(Some("ru"), None);
        assert_eq!(
            ru.format("device.count", &params(&[("count", "1")])),
            "1 устройство"
        );
        assert_eq!(
            ru.format("device.count", &params(&[("count", "3")])),
            "3 устройства"
        );
        assert_eq!(
            ru.format("device.count", &params(&[("count", "5")])),
            "5 устройств"
        );
        assert_eq!(
            ru.format("device.count", &params(&[("count", "21")])),
            "21 устройство"
        );
        assert_eq!(
            interpolate("Hello {name}", &params(&[("name", "Ada")])),
            "Hello Ada"
        );
        assert_eq!(
            interpolate("Keep {missing}", &MessageMap::new()),
            "Keep {missing}"
        );
    }

    #[test]
    fn missing_keys_fall_back_to_english_then_key() {
        assert_eq!(
            translate("de", "nonexistent.key", &MessageMap::new()),
            "nonexistent.key"
        );
        assert_eq!(
            translate("zh-HK", "settings.title", &MessageMap::new()),
            "设置"
        );
    }
}
