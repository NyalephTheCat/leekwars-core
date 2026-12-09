use std::fmt;

/// An API token. `Debug` and `Display` never show it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// Wraps a token.
    pub fn new(token: impl Into<String>) -> Self {
        Token(token.into())
    }

    /// Reads a token from the environment: `LEEKWARS_TOKEN` for the default account, or
    /// `LEEKWARS_TOKEN_<NAME>` (upper-cased) for a named one. Empty values count as absent.
    pub fn from_env(account: Option<&str>) -> Option<Self> {
        let var = match account {
            None | Some("default") => "LEEKWARS_TOKEN".to_owned(),
            Some(name) => format!("LEEKWARS_TOKEN_{}", name.to_uppercase()),
        };
        std::env::var(var)
            .ok()
            .filter(|t| !t.trim().is_empty())
            .map(|t| Token(t.trim().to_owned()))
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }

    /// The secret itself, to hand to a credential store (an OS keyring) and nowhere else:
    /// never print, log or write it to a file.
    pub fn secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_printed() {
        let t = Token::new("secret-value");
        assert!(!format!("{t:?} {t}").contains("secret"));
    }
}
