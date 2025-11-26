use clap::{Parser, Subcommand};
use std::path::PathBuf;

fn get_default_config_path() -> PathBuf {
    dirs::home_dir().unwrap().join(".pa").join("config.json")
}

#[derive(Parser)]
#[command(name = "pa")]
#[command(about = "Manage port assignments for projects")]
pub struct Cli {
    #[doc = "Path to config file"]
    #[arg(long, short, global = true, default_value = get_default_config_path().into_os_string())]
    pub config: PathBuf,

    #[doc = "Overwrite existing port assignments"]
    #[arg(long, short, global = true)]
    pub force: bool,

    #[doc = "Assign next available port in range sequentially"]
    #[arg(long, short, global = true)]
    pub sequential: bool,

    #[doc = "Check if ports are in use before assigning"]
    #[arg(long, short = 'C', global = true)]
    pub check_ports: bool,

    #[doc = "Path to the project directory"]
    #[arg(long, short, global = true, default_value = get_default_project_path().into_os_string())]
    pub project_path: PathBuf,

    #[command(subcommand)]
    pub command: Commands,
}

fn get_default_project_path() -> PathBuf {
    std::env::current_dir().unwrap()
}

#[derive(Subcommand)]
pub enum Commands {
    #[doc = "Assign ports for services in a project"]
    #[command(aliases = ["add", "new"])]
    Assign {
        #[doc = "Service to assign port for (e.g., next, db, redis)"]
        #[arg(long, short = 'S', default_value = "default")]
        service: String,

        #[doc = "Preset to use for port assignment"]
        #[arg(long, short = 'P')]
        preset: Option<String>,
    },

    #[doc = "List all port assignments or for a specific project"]
    #[command(alias = "ls")]
    List,

    #[doc = "Remove port assignments for a service"]
    #[command(alias = "rm")]
    Remove {
        #[doc = "Service to remove, if not specified, removes all services"]
        #[arg(long, short = 'S')]
        service: Option<String>,
    },

    #[doc = "Inject port assignments into .env file"]
    #[command(alias = "insert")]
    Inject {
        #[doc = "Injection mode: append (don't overwrite), update (overwrite existing), template (create .env.example)"]
        #[arg(long, short, default_value = "update")]
        mode: String,

        #[doc = "Path to the env file"]
        #[arg(long, short = 'E', default_value = get_default_project_path().join(".env").into_os_string())]
        env_file: PathBuf,
    },

    #[doc = "Show port assignment for a project or specific service"]
    #[command(aliases = ["display"])]
    Show {
        #[doc = "Optional service name to show specific port"]
        #[arg(long, short = 'S')]
        service: Option<String>,
    },

    #[doc = "Add a port range preset for a service"]
    Preset {
        #[command(subcommand)]
        command: PresetCommand,
    },
}

#[derive(Subcommand)]
pub enum PresetCommand {
    #[doc = "Add a port range preset"]
    #[command(alias = "new")]
    Add {
        #[doc = "Service name"]
        #[arg(long, short = 'N')]
        name: String,

        #[doc = "Start port (inclusive)"]
        #[arg(long, short = 'S')]
        start: u16,

        #[doc = "End port (exclusive)"]
        #[arg(long, short)]
        end: u16,

        #[doc = "Overwrite existing preset"]
        #[arg(long, short = 'O')]
        overwrite: bool,
    },

    #[doc = "Remove a port range preset"]
    #[command(alias = "rm")]
    Remove {
        #[doc = "Service name to remove"]
        #[arg(long, short = 'N')]
        name: String,
    },

    #[doc = "List all port range presets"]
    #[command(alias = "ls")]
    List,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_assign_command() {
        let cli = Cli::parse_from(["pa", "assign", "--service", "next"]);
        match cli.command {
            Commands::Assign { service, preset } => {
                assert_eq!(service, "next");
                assert_eq!(preset, None);
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_assign_with_preset() {
        let cli = Cli::parse_from(["pa", "assign", "--service", "next", "--preset", "nextjs"]);
        match cli.command {
            Commands::Assign { service, preset } => {
                assert_eq!(service, "next");
                assert_eq!(preset, Some("nextjs".to_string()));
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_assign_default_service() {
        let cli = Cli::parse_from(["pa", "assign"]);
        match cli.command {
            Commands::Assign { service, preset } => {
                assert_eq!(service, "default");
                assert_eq!(preset, None);
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_assign_alias_add() {
        let cli = Cli::parse_from(["pa", "add", "--service", "db"]);
        match cli.command {
            Commands::Assign { service, .. } => {
                assert_eq!(service, "db");
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_assign_alias_new() {
        let cli = Cli::parse_from(["pa", "new", "--service", "redis"]);
        match cli.command {
            Commands::Assign { service, .. } => {
                assert_eq!(service, "redis");
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_list_command() {
        let cli = Cli::parse_from(["pa", "list"]);
        match cli.command {
            Commands::List => {}
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_parse_list_alias_ls() {
        let cli = Cli::parse_from(["pa", "ls"]);
        match cli.command {
            Commands::List => {}
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_parse_remove_command() {
        let cli = Cli::parse_from(["pa", "remove", "--service", "next"]);
        match cli.command {
            Commands::Remove { service } => {
                assert_eq!(service, Some("next".to_string()));
            }
            _ => panic!("Expected Remove command"),
        }
    }

    #[test]
    fn test_parse_remove_empty_service() {
        let cli = Cli::parse_from(["pa", "remove"]);
        match cli.command {
            Commands::Remove { service } => {
                assert!(service.is_none());
            }
            _ => panic!("Expected Remove command"),
        }
    }

    #[test]
    fn test_parse_remove_alias_rm() {
        let cli = Cli::parse_from(["pa", "rm", "--service", "next"]);
        match cli.command {
            Commands::Remove { service } => {
                assert_eq!(service, Some("next".to_string()));
            }
            _ => panic!("Expected Remove command"),
        }
    }

    #[test]
    fn test_parse_inject_command() {
        let cli = Cli::parse_from(["pa", "inject", "--mode", "append"]);
        match cli.command {
            Commands::Inject { mode, env_file } => {
                assert_eq!(mode, "append");
                assert_eq!(env_file, get_default_project_path().join(".env"));
            }
            _ => panic!("Expected Inject command"),
        }
    }

    #[test]
    fn test_parse_inject_default_mode() {
        let cli = Cli::parse_from(["pa", "inject"]);
        match cli.command {
            Commands::Inject { mode, env_file } => {
                assert_eq!(mode, "update");
                assert_eq!(env_file, get_default_project_path().join(".env"));
            }
            _ => panic!("Expected Inject command"),
        }
    }

    #[test]
    fn test_parse_inject_custom_env_file() {
        let cli = Cli::parse_from(["pa", "inject", "--env-file", "/custom/path/.env"]);
        match cli.command {
            Commands::Inject { mode, env_file } => {
                assert_eq!(mode, "update");
                assert_eq!(env_file, std::path::PathBuf::from("/custom/path/.env"));
            }
            _ => panic!("Expected Inject command"),
        }
    }

    #[test]
    fn test_parse_inject_short_env_file() {
        let cli = Cli::parse_from(["pa", "inject", "-E", "/test/.env.example"]);
        match cli.command {
            Commands::Inject { mode, env_file } => {
                assert_eq!(mode, "update");
                assert_eq!(env_file, std::path::PathBuf::from("/test/.env.example"));
            }
            _ => panic!("Expected Inject command"),
        }
    }

    #[test]
    fn test_parse_inject_alias_insert() {
        let cli = Cli::parse_from(["pa", "insert"]);
        match cli.command {
            Commands::Inject { .. } => {}
            _ => panic!("Expected Inject command"),
        }
    }

    #[test]
    fn test_parse_show_command() {
        let cli = Cli::parse_from(["pa", "show", "--service", "next"]);
        match cli.command {
            Commands::Show { service } => {
                assert_eq!(service, Some("next".to_string()));
            }
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_parse_show_no_service() {
        let cli = Cli::parse_from(["pa", "show"]);
        match cli.command {
            Commands::Show { service } => {
                assert_eq!(service, None);
            }
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_parse_show_alias_display() {
        let cli = Cli::parse_from(["pa", "display"]);
        match cli.command {
            Commands::Show { .. } => {}
            _ => panic!("Expected Show command"),
        }
    }

    #[test]
    fn test_parse_preset_add() {
        let cli = Cli::parse_from([
            "pa", "preset", "add", "--name", "nextjs", "--start", "30000", "--end", "30500",
        ]);
        match cli.command {
            Commands::Preset {
                command:
                    PresetCommand::Add {
                        name,
                        start,
                        end,
                        overwrite,
                    },
            } => {
                assert_eq!(name, "nextjs");
                assert_eq!(start, 30000);
                assert_eq!(end, 30500);
                assert!(!overwrite);
            }
            _ => panic!("Expected Preset Add command"),
        }
    }

    #[test]
    fn test_parse_preset_add_with_overwrite() {
        let cli = Cli::parse_from([
            "pa",
            "preset",
            "add",
            "--name",
            "db",
            "--start",
            "50000",
            "--end",
            "51000",
            "--overwrite",
        ]);
        match cli.command {
            Commands::Preset {
                command:
                    PresetCommand::Add {
                        name,
                        start,
                        end,
                        overwrite,
                    },
            } => {
                assert_eq!(name, "db");
                assert_eq!(start, 50000);
                assert_eq!(end, 51000);
                assert!(overwrite);
            }
            _ => panic!("Expected Preset Add command with overwrite"),
        }
    }

    #[test]
    fn test_parse_preset_add_overwrite_short_flag() {
        let cli = Cli::parse_from([
            "pa", "preset", "add", "--name", "redis", "--start", "60000", "--end", "61000", "-O",
        ]);
        match cli.command {
            Commands::Preset {
                command:
                    PresetCommand::Add {
                        name,
                        start,
                        end,
                        overwrite,
                    },
            } => {
                assert_eq!(name, "redis");
                assert_eq!(start, 60000);
                assert_eq!(end, 61000);
                assert!(overwrite);
            }
            _ => panic!("Expected Preset Add command with overwrite"),
        }
    }

    #[test]
    fn test_parse_preset_add_alias_new() {
        let cli = Cli::parse_from([
            "pa", "preset", "new", "--name", "redis", "--start", "60000", "--end", "61000",
        ]);
        match cli.command {
            Commands::Preset {
                command: PresetCommand::Add { name, .. },
            } => {
                assert_eq!(name, "redis");
            }
            _ => panic!("Expected Preset Add command"),
        }
    }

    #[test]
    fn test_parse_preset_remove() {
        let cli = Cli::parse_from(["pa", "preset", "remove", "--name", "nextjs"]);
        match cli.command {
            Commands::Preset {
                command: PresetCommand::Remove { name },
            } => {
                assert_eq!(name, "nextjs");
            }
            _ => panic!("Expected Preset Remove command"),
        }
    }

    #[test]
    fn test_parse_preset_remove_alias_rm() {
        let cli = Cli::parse_from(["pa", "preset", "rm", "--name", "db"]);
        match cli.command {
            Commands::Preset {
                command: PresetCommand::Remove { name },
            } => {
                assert_eq!(name, "db");
            }
            _ => panic!("Expected Preset Remove command"),
        }
    }

    #[test]
    fn test_parse_preset_list() {
        let cli = Cli::parse_from(["pa", "preset", "list"]);
        match cli.command {
            Commands::Preset {
                command: PresetCommand::List,
            } => {}
            _ => panic!("Expected Preset List command"),
        }
    }

    #[test]
    fn test_parse_preset_list_alias_ls() {
        let cli = Cli::parse_from(["pa", "preset", "ls"]);
        match cli.command {
            Commands::Preset {
                command: PresetCommand::List,
            } => {}
            _ => panic!("Expected Preset List command"),
        }
    }

    #[test]
    fn test_parse_global_flags() {
        let cli = Cli::parse_from([
            "pa",
            "--force",
            "--sequential",
            "assign",
            "--service",
            "next",
        ]);
        assert!(cli.force);
        assert!(cli.sequential);
        assert!(!cli.check_ports);
        match cli.command {
            Commands::Assign { service, .. } => {
                assert_eq!(service, "next");
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_parse_custom_config_path() {
        let cli = Cli::parse_from(["pa", "--config", "/custom/path/config.json", "list"]);
        assert_eq!(
            cli.config,
            std::path::PathBuf::from("/custom/path/config.json")
        );
    }

    #[test]
    fn test_parse_custom_project_path() {
        let cli = Cli::parse_from(["pa", "--project-path", "/custom/project", "show"]);
        assert_eq!(
            cli.project_path,
            std::path::PathBuf::from("/custom/project")
        );
    }

    #[test]
    fn test_parse_short_flags() {
        let cli = Cli::parse_from([
            "pa", "-f", "-s", "-C", "-p", "/test", "assign", "-S", "next", "-P", "nextjs",
        ]);
        assert!(cli.force);
        assert!(cli.sequential);
        assert!(cli.check_ports);
        assert_eq!(cli.project_path, std::path::PathBuf::from("/test"));
        match cli.command {
            Commands::Assign { service, preset } => {
                assert_eq!(service, "next");
                assert_eq!(preset, Some("nextjs".to_string()));
            }
            _ => panic!("Expected Assign command"),
        }
    }

    #[test]
    fn test_get_default_config_path() {
        let path = get_default_config_path();
        assert!(path.to_string_lossy().contains(".pa"));
        assert!(path.to_string_lossy().contains("config.json"));

        if let Some(home) = dirs::home_dir() {
            assert!(path.starts_with(&home));
        }
    }

    #[test]
    fn test_get_default_project_path() {
        let path = get_default_project_path();

        let current_dir = std::env::current_dir().unwrap();
        assert_eq!(path, current_dir);
    }
}
