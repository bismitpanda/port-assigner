use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type PortRange = std::ops::Range<u16>;

pub fn default_presets() -> HashMap<String, PortRange> {
    HashMap::new()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default = "default_presets")]
    pub presets: HashMap<String, PortRange>,
    #[serde(default)]
    pub projects: HashMap<String, HashMap<String, u16>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_presets() {
        let presets = default_presets();
        assert!(presets.is_empty());
    }

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.presets.is_empty());
        assert!(config.projects.is_empty());
    }

    #[test]
    fn test_config_serialization() {
        let mut config = Config::default();
        config.presets.insert("nextjs".to_string(), 30000..30500);
        config.projects.insert(
            "/test/project".to_string(),
            HashMap::from([("next".to_string(), 30000)]),
        );

        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("presets"));
        assert!(json.contains("projects"));
        assert!(json.contains("nextjs"));
        assert!(json.contains("30000"));

        let deserialized: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.presets.len(), 1);
        assert_eq!(deserialized.projects.len(), 1);
    }
}
