use crate::models::Config;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn load_config(config_path: &Path) -> Result<Config> {
    if !config_path.exists() {
        return Ok(Config::default());
    }

    let content = fs::read_to_string(config_path)
        .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;

    let config: Config = serde_json::from_str(&content).context("Failed to parse config file")?;

    Ok(config)
}

pub fn save_config(config: &Config, config_path: &Path) -> Result<()> {
    let content = serde_json::to_string_pretty(config).context("Failed to serialize config")?;

    fs::write(config_path, content)
        .with_context(|| format!("Failed to write config file: {}", config_path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Config;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_load_config_nonexistent() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("nonexistent.json");

        let config = load_config(config_path.as_path()).unwrap();
        assert!(config.presets.is_empty());
        assert!(config.projects.is_empty());
    }

    #[test]
    fn test_save_and_load_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("test_config.json");

        let mut config = Config::default();
        config.presets.insert("nextjs".to_string(), 30000..30500);
        config.projects.insert(
            "/test/project".to_string(),
            HashMap::from([("next".to_string(), 30000)]),
        );

        save_config(&config, config_path.as_path()).unwrap();

        let loaded = load_config(config_path.as_path()).unwrap();
        assert_eq!(loaded.presets.len(), 1);
        assert_eq!(loaded.projects.len(), 1);
        assert_eq!(loaded.presets.get("nextjs"), Some(&(30000..30500)));
    }

    #[test]
    fn test_load_config_invalid_json() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("invalid.json");

        fs::write(&config_path, "invalid json").unwrap();

        let result = load_config(config_path.as_path());
        assert!(result.is_err());
    }
}
