use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvMode {
    Append,
    Update,
    Template,
}

impl std::str::FromStr for EnvMode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "append" => Ok(Self::Append),
            "update" => Ok(Self::Update),
            "template" => Ok(Self::Template),
            _ => anyhow::bail!("Invalid mode: {s}. Must be one of: append, update, template"),
        }
    }
}

pub fn parse_env_file(path: &Path) -> Result<HashMap<String, String>> {
    if !path.exists() {
        return Ok(HashMap::new());
    }

    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read .env file: {}", path.display()))?;

    let mut env_vars = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_string();
            let value = value.trim().to_string();
            env_vars.insert(key, value);
        }
    }

    Ok(env_vars)
}

fn service_to_env_var(service: &str) -> String {
    service.to_uppercase() + "_PORT"
}

pub fn inject_to_env(
    env_file: &Path,
    assignments: &HashMap<String, u16>,
    mode: EnvMode,
) -> Result<()> {
    let mut env_vars = if mode == EnvMode::Append || mode == EnvMode::Update {
        parse_env_file(&env_file)?
    } else {
        HashMap::new()
    };

    for (service, port) in assignments {
        let env_key = service_to_env_var(service);
        match mode {
            EnvMode::Append => {
                env_vars.entry(env_key).or_insert_with(|| port.to_string());
            }
            EnvMode::Update | EnvMode::Template => {
                env_vars.insert(env_key, port.to_string());
            }
        }
    }

    let mut content = String::new();
    for (key, value) in &env_vars {
        writeln!(&mut content, "{key}={value}")?;
    }

    fs::write(&env_file, content)
        .with_context(|| format!("Failed to write .env file: {}", env_file.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_parse_env_file_nonexistent() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        let env_vars = parse_env_file(&env_file).unwrap();
        assert!(env_vars.is_empty());
    }

    #[test]
    fn test_parse_env_file() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        fs::write(
            &env_file,
            "NEXT_PORT=30000\nDB_PORT=50000\n# Comment line\nREDIS_PORT=60000\n",
        )
        .unwrap();

        let env_vars = parse_env_file(&env_file).unwrap();
        assert_eq!(env_vars.len(), 3);
        assert_eq!(env_vars.get("NEXT_PORT"), Some(&"30000".to_string()));
        assert_eq!(env_vars.get("DB_PORT"), Some(&"50000".to_string()));
        assert_eq!(env_vars.get("REDIS_PORT"), Some(&"60000".to_string()));
    }

    #[test]
    fn test_parse_env_file_with_whitespace() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        fs::write(&env_file, "  NEXT_PORT  =  30000  \n  DB_PORT=50000  \n").unwrap();

        let env_vars = parse_env_file(&env_file).unwrap();
        assert_eq!(env_vars.len(), 2);
        assert_eq!(env_vars.get("NEXT_PORT"), Some(&"30000".to_string()));
        assert_eq!(env_vars.get("DB_PORT"), Some(&"50000".to_string()));
    }

    #[test]
    fn test_parse_env_file_empty_lines_and_comments() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        fs::write(
            &env_file,
            "\n# This is a comment\n\nNEXT_PORT=30000\n\n# Another comment\n",
        )
        .unwrap();

        let env_vars = parse_env_file(&env_file).unwrap();
        assert_eq!(env_vars.len(), 1);
        assert_eq!(env_vars.get("NEXT_PORT"), Some(&"30000".to_string()));
    }

    #[test]
    fn test_inject_to_env_append_mode() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        // Create existing .env file
        fs::write(&env_file, "EXISTING_VAR=12345\nNEXT_PORT=99999\n").unwrap();

        let assignments = HashMap::from([("next".to_string(), 30000), ("db".to_string(), 50000)]);

        inject_to_env(&env_file, &assignments, EnvMode::Append).unwrap();

        let content = fs::read_to_string(&env_file).unwrap();
        assert!(content.contains("EXISTING_VAR=12345"));
        assert!(content.contains("NEXT_PORT=99999")); // Should not be overwritten
        assert!(content.contains("DB_PORT=50000"));
    }

    #[test]
    fn test_inject_to_env_update_mode() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        // Create existing .env file
        fs::write(&env_file, "EXISTING_VAR=12345\nNEXT_PORT=99999\n").unwrap();

        let assignments = HashMap::from([("next".to_string(), 30000), ("db".to_string(), 50000)]);

        inject_to_env(&env_file, &assignments, EnvMode::Update).unwrap();

        let content = fs::read_to_string(&env_file).unwrap();
        assert!(content.contains("EXISTING_VAR=12345"));
        assert!(content.contains("NEXT_PORT=30000")); // Should be overwritten
        assert!(content.contains("DB_PORT=50000"));
    }

    #[test]
    fn test_inject_to_env_template_mode() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env.example");

        let assignments = HashMap::from([
            ("next".to_string(), 30000),
            ("db".to_string(), 50000),
            ("redis".to_string(), 60000),
        ]);

        inject_to_env(&env_file, &assignments, EnvMode::Template).unwrap();

        let content = fs::read_to_string(&env_file).unwrap();
        assert!(content.contains("NEXT_PORT=30000"));
        assert!(content.contains("DB_PORT=50000"));
        assert!(content.contains("REDIS_PORT=60000"));
    }

    #[test]
    fn test_inject_to_env_new_file() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        let assignments = HashMap::from([("next".to_string(), 30000), ("db".to_string(), 50000)]);

        inject_to_env(&env_file, &assignments, EnvMode::Update).unwrap();

        let content = fs::read_to_string(&env_file).unwrap();
        assert!(content.contains("NEXT_PORT=30000"));
        assert!(content.contains("DB_PORT=50000"));
    }

    #[test]
    fn test_inject_to_env_multiple_services() {
        let temp_dir = TempDir::new().unwrap();
        let env_file = temp_dir.path().join(".env");

        let assignments = HashMap::from([
            ("next".to_string(), 30000),
            ("db".to_string(), 50000),
            ("redis".to_string(), 60000),
            ("hono".to_string(), 40000),
        ]);

        inject_to_env(&env_file, &assignments, EnvMode::Update).unwrap();

        let env_vars = parse_env_file(&env_file).unwrap();
        assert_eq!(env_vars.len(), 4);
        assert_eq!(env_vars.get("NEXT_PORT"), Some(&"30000".to_string()));
        assert_eq!(env_vars.get("DB_PORT"), Some(&"50000".to_string()));
        assert_eq!(env_vars.get("REDIS_PORT"), Some(&"60000".to_string()));
        assert_eq!(env_vars.get("HONO_PORT"), Some(&"40000".to_string()));
    }

    #[test]
    fn test_env_mode_from_str() {
        assert_eq!("append".parse::<EnvMode>().unwrap(), EnvMode::Append);
        assert_eq!("update".parse::<EnvMode>().unwrap(), EnvMode::Update);
        assert_eq!("template".parse::<EnvMode>().unwrap(), EnvMode::Template);
        assert!("invalid".parse::<EnvMode>().is_err());
    }
}
