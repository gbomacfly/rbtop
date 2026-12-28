//! Language of the interface. Both texts stand next to each other where they are
//! used: `lang.t("english", "deutsch")`. Keys, option names and JSON are the same
//! in every language.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    De,
}

pub const LANGUAGES: [&str; 3] = ["auto", "en", "de"];

impl Lang {
    /// `opt` is the option `language`; auto takes the locale of the environment.
    pub fn detect(opt: &str, env: impl Fn(&str) -> Option<String>) -> Lang {
        let locale = match opt {
            "en" => return Lang::En,
            "de" => return Lang::De,
            _ => ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| env(k).filter(|v| !v.is_empty())).unwrap_or_default(),
        };
        // de, de_DE.UTF-8, de_AT@euro
        if locale.split(['_', '.', '@']).next() == Some("de") { Lang::De } else { Lang::En }
    }

    pub fn from_config(cfg: &crate::config::Config) -> Lang {
        Lang::detect(&cfg.language, |k| std::env::var(k).ok())
    }

    #[inline]
    pub fn t<T>(self, en: T, de: T) -> T {
        match self {
            Lang::En => en,
            Lang::De => de,
        }
    }

    pub fn state(self, state: char) -> &'static str {
        match self {
            Lang::En => crate::procs::state_name(state),
            Lang::De => match state {
                'R' => "Läuft",
                'S' => "Schläft",
                'D' => "Wartet (E/A)",
                'Z' => "Zombie",
                'T' => "Angehalten",
                't' => "Verfolgt",
                'I' => "Untätig",
                'X' => "Tot",
                _ => "Unbekannt",
            },
        }
    }

    /// Name of a sorting (the values of `proc_sorting`) for display.
    pub fn sorting(self, s: &str) -> &str {
        match (self, s) {
            (Lang::De, "program") => "programm",
            (Lang::De, "arguments") => "argumente",
            (Lang::De, "user") => "benutzer",
            (Lang::De, "memory") => "speicher",
            (Lang::De, "cpu lazy") => "cpu ruhig",
            (Lang::De, "cpu responsive") => "cpu direkt",
            _ => s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection() {
        let d = |opt: &str, env: &[(&str, &str)]| Lang::detect(opt, |k| env.iter().find(|e| e.0 == k).map(|e| e.1.to_string()));
        assert_eq!(d("auto", &[]), Lang::En);
        assert_eq!(d("auto", &[("LANG", "de_DE.UTF-8")]), Lang::De);
        assert_eq!(d("auto", &[("LANG", "de")]), Lang::De);
        assert_eq!(d("auto", &[("LANG", "de_DE.UTF-8"), ("LC_ALL", "C")]), Lang::En);
        assert_eq!(d("auto", &[("LANG", "en_US.UTF-8"), ("LC_ALL", ""), ("LC_MESSAGES", "de_AT@euro")]), Lang::De);
        assert_eq!(d("auto", &[("LANG", "der_IN")]), Lang::En);
        assert_eq!(d("en", &[("LANG", "de_DE.UTF-8")]), Lang::En);
        assert_eq!(d("de", &[]), Lang::De);
    }

    /// The version in both man pages is easy to forget.
    #[test]
    fn man_pages_have_the_version() {
        for m in [include_str!("../rbtop.1"), include_str!("../rbtop.de.1")] {
            let first = m.lines().next().unwrap();
            assert!(first.contains(concat!("\"rbtop ", env!("CARGO_PKG_VERSION"), "\"")), "{first}");
        }
    }
}
