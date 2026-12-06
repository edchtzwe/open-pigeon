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
    pub fn code(&self) -> &'static str {
        match self {
            ProviderType::Discord => "discord",
            ProviderType::Ntfy => "ntfy",
            ProviderType::Telegram => "telegram",
            ProviderType::WhatsApp => "whatsapp",
        }
    }

    /// Display name as stored in `webhook_provider_types.name`.
    pub fn name(&self) -> &'static str {
        match self {
            ProviderType::Discord => "Discord",
            ProviderType::Ntfy => "ntfy",
            ProviderType::Telegram => "Telegram",
            ProviderType::WhatsApp => "WhatsApp",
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
    fn display_names() {
        assert_eq!(ProviderType::Discord.name(), "Discord");
        assert_eq!(ProviderType::Ntfy.name(), "ntfy");
    }
}
