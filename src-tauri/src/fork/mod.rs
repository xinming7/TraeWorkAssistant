//! Fork distribution identity.
//!
//! These values isolate the macOS fork from the upstream app while keeping the
//! upstream Windows build unchanged. Keep identity decisions in this module and
//! consume them from config or platform helpers rather than duplicating literals.

pub const APP_NAME: &str = "AI Work 助手 Fork";
pub const BUNDLE_ID: &str = "com.xinming7.aiwork.assistant.fork";
pub const DATA_DIR_NAME: &str = "AIWorkAssistantFork";
pub const KEYCHAIN_SERVICE: &str = "com.xinming7.aiwork.assistant.fork.vault";
pub const DEFAULT_API_PORT: u16 = 7866;
pub const DEFAULT_PROXY_PORT: u16 = 8900;
pub const AUTO_UPDATES_ENABLED: bool = false;
pub const REPOSITORY: &str = "https://github.com/xinming7/TraeWorkAssistant";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_distinct_from_upstream() {
        assert_ne!(APP_NAME, "AI Work 助手");
        assert_ne!(BUNDLE_ID, "com.aiwork.assistant");
        assert_ne!(DATA_DIR_NAME, "AIWorkAssistant");
        assert_ne!(KEYCHAIN_SERVICE, "com.aiwork.assistant.vault");
        assert_ne!(DEFAULT_API_PORT, 7864);
        assert_ne!(DEFAULT_PROXY_PORT, 8899);
    }
}
