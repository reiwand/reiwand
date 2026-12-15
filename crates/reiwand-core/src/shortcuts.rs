use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shortcuts {
    pub enabled: bool,
    pub next: String,
    pub previous: String,
    pub apply: String,
    pub cancel: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            enabled: false,
            next: "LOGO+ALT+N".into(),
            previous: "LOGO+ALT+P".into(),
            apply: "LOGO+ALT+Return".into(),
            cancel: "LOGO+ALT+Escape".into(),
        }
    }
}

impl Shortcuts {
    pub const MAX_LEN: usize = 64;
    /// The word for an action that has no key combination.
    pub const NONE: &str = "none";

    pub fn trigger(text: &str) -> Option<&str> {
        let text = text.trim();
        if text == Self::NONE {
            return None;
        }
        let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        (text.len() <= Self::MAX_LEN && text.split('+').all(part)).then_some(text)
    }

    /// A key combination, or the word for none.
    pub fn accepts(text: &str) -> bool {
        text.trim() == Self::NONE || Self::trigger(text).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::Shortcuts;

    #[test]
    fn only_plain_key_combinations_are_proposed() {
        assert_eq!(Shortcuts::trigger(" CTRL+ALT+Page_Down "), Some("CTRL+ALT+Page_Down"));
        assert_eq!(Shortcuts::trigger(&Shortcuts::default().next), Some("LOGO+ALT+N"));
        for bad in ["", "CTRL+", "CTRL++N", "CTRL+ALT+N;rm", &"A+".repeat(40)] {
            assert_eq!(Shortcuts::trigger(bad), None, "{bad}");
            assert!(!Shortcuts::accepts(bad), "{bad}");
        }
    }

    #[test]
    fn none_is_an_action_without_keys() {
        assert_eq!(Shortcuts::trigger(Shortcuts::NONE), None);
        assert!(Shortcuts::accepts(" none "));
        assert!(Shortcuts::accepts("LOGO+ALT+N"));
    }
}
