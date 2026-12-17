use std::collections::HashMap;
use std::fmt;

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ru;
mod tr;

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    English,
    Turkish,
    French,
    German,
    Spanish,
    Italian,
    Russian,
}

impl Language {
    pub fn code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Turkish => "tr",
            Language::French => "fr",
            Language::German => "de",
            Language::Spanish => "es",
            Language::Italian => "it",
            Language::Russian => "ru",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Turkish => "Türkçe",
            Language::French => "Français",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
            Language::Italian => "Italiano",
            Language::Russian => "Русский",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "tr" | "turkish" => Language::Turkish,
            "fr" | "french" | "francais" | "français" => Language::French,
            "de" | "german" | "deutsch" => Language::German,
            "es" | "spanish" | "espanol" | "español" => Language::Spanish,
            "it" | "italian" | "italiano" => Language::Italian,
            "ru" | "russian" | "русский" => Language::Russian,
            _ => Language::English,
        }
    }

    pub fn detect() -> Self {
        for var in &["LANG", "LC_ALL"] {
            if let Ok(val) = std::env::var(var) {
                let lower = val.to_lowercase();
                if lower.starts_with("tr") {
                    return Language::Turkish;
                } else if lower.starts_with("fr") {
                    return Language::French;
                } else if lower.starts_with("de") {
                    return Language::German;
                } else if lower.starts_with("es") {
                    return Language::Spanish;
                } else if lower.starts_with("it") {
                    return Language::Italian;
                } else if lower.starts_with("ru") {
                    return Language::Russian;
                }
            }
        }
        Language::English
    }

    pub fn next(&self) -> Self {
        match self {
            Language::English => Language::Turkish,
            Language::Turkish => Language::French,
            Language::French => Language::German,
            Language::German => Language::Spanish,
            Language::Spanish => Language::Italian,
            Language::Italian => Language::Russian,
            Language::Russian => Language::English,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Language::English => Language::Russian,
            Language::Turkish => Language::English,
            Language::French => Language::Turkish,
            Language::German => Language::French,
            Language::Spanish => Language::German,
            Language::Italian => Language::Spanish,
            Language::Russian => Language::Italian,
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

pub struct Translator {
    lang: Language,
    en_dict: HashMap<&'static str, &'static str>,
    tr_dict: HashMap<&'static str, &'static str>,
    fr_dict: HashMap<&'static str, &'static str>,
    de_dict: HashMap<&'static str, &'static str>,
    es_dict: HashMap<&'static str, &'static str>,
    it_dict: HashMap<&'static str, &'static str>,
    ru_dict: HashMap<&'static str, &'static str>,
}

impl Translator {
    pub fn new(lang: Language) -> Self {
        Self {
            lang,
            en_dict: en::dict(),
            tr_dict: tr::dict(),
            fr_dict: fr::dict(),
            de_dict: de::dict(),
            es_dict: es::dict(),
            it_dict: it::dict(),
            ru_dict: ru::dict(),
        }
    }

    pub fn t(&self, key: &str) -> String {
        let val = match self.lang {
            Language::English => self.en_dict.get(key),
            Language::Turkish => self.tr_dict.get(key),
            Language::French => self.fr_dict.get(key),
            Language::German => self.de_dict.get(key),
            Language::Spanish => self.es_dict.get(key),
            Language::Italian => self.it_dict.get(key),
            Language::Russian => self.ru_dict.get(key),
        };
        val.or_else(|| self.en_dict.get(key))
            .copied()
            .unwrap_or(key)
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_languages_have_keys() {
        let en = en::dict();
        let tr = tr::dict();
        let fr = fr::dict();
        let de = de::dict();
        let es = es::dict();
        let it = it::dict();
        let ru = ru::dict();

        for key in en.keys() {
            assert!(tr.contains_key(key), "TR missing key: {}", key);
            assert!(fr.contains_key(key), "FR missing key: {}", key);
            assert!(de.contains_key(key), "DE missing key: {}", key);
            assert!(es.contains_key(key), "ES missing key: {}", key);
            assert!(it.contains_key(key), "IT missing key: {}", key);
            assert!(ru.contains_key(key), "RU missing key: {}", key);
        }
    }

    #[test]
    fn test_no_extra_keys_in_translations() {
        let en = en::dict();
        for (name, dict) in [
            ("TR", tr::dict()),
            ("FR", fr::dict()),
            ("DE", de::dict()),
            ("ES", es::dict()),
            ("IT", it::dict()),
            ("RU", ru::dict()),
        ] {
            for key in dict.keys() {
                assert!(en.contains_key(key), "{} has unknown key: {}", name, key);
            }
            for (key, val) in dict.iter() {
                assert!(!val.trim().is_empty(), "{} empty value for {}", name, key);
            }
        }
    }

    #[test]
    fn test_language_cycling() {
        let lang = Language::English;
        assert_eq!(lang.code(), "en");
        assert_eq!(lang.name(), "English");
        let next = lang.next();
        assert_eq!(next, Language::Turkish);
        assert_eq!(lang.prev(), Language::Russian);
    }
}
