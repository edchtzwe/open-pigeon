//! Webhook providers open-pigeon can post to.
//!
//! One enum, one `match` arm per provider — the README's provider catalogue
//! as code. Codes match the seed rows in the data model.

/// A supported webhook provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderType {
    Discord,
    Ntfy,
    Telegram,
    WhatsApp,
}

impl ProviderType {
    /// Machine code as stored in `webhook_provider_types.code`.
    ///
    /// The code is the only provider identifier Rust owns — it is the dispatch
    /// key and the join key into `webhook_provider_types`. Display names and
    /// row ids live in the database; look them up by code, never pin them here.
    pub fn code(&self) -> &'static str {
        match self {
            ProviderType::Discord => "discord",
            ProviderType::Ntfy => "ntfy",
            ProviderType::Telegram => "telegram",
            ProviderType::WhatsApp => "whatsapp",
        }
    }

    /// Map a stored `webhook_provider_types.code` back to the dispatch enum.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "discord" => Some(ProviderType::Discord),
            "ntfy" => Some(ProviderType::Ntfy),
            "telegram" => Some(ProviderType::Telegram),
            "whatsapp" => Some(ProviderType::WhatsApp),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ProviderType;

    #[test]
    fn codes_match_readme_seed_rows() {
        assert_eq!(ProviderType::Discord.code(), "discord");
        assert_eq!(ProviderType::Ntfy.code(), "ntfy");
        assert_eq!(ProviderType::Telegram.code(), "telegram");
        assert_eq!(ProviderType::WhatsApp.code(), "whatsapp");
    }

    #[test]
    fn from_code_round_trips_every_variant() {
        for provider in [
            ProviderType::Discord,
            ProviderType::Ntfy,
            ProviderType::Telegram,
            ProviderType::WhatsApp,
        ] {
            assert_eq!(ProviderType::from_code(provider.code()), Some(provider));
        }
    }

    #[test]
    fn from_code_rejects_unknown_codes() {
        assert_eq!(ProviderType::from_code("sms"), None);
        assert_eq!(ProviderType::from_code(""), None);
        assert_eq!(ProviderType::from_code("Discord"), None);
    }
}
