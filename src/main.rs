#![warn(clippy::nursery, clippy::pedantic)]

mod cli;
mod env;
mod models;
mod ports;
mod storage;

use std::path::Path;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Commands};
use env::EnvMode;
use storage::{load_config, save_config};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Assign { service, preset } => {
            handle_assign(&cli, service, preset)?;
        }
        Commands::List => {
            handle_list(&cli)?;
        }
        Commands::Remove { service } => {
            handle_remove(&cli, service.as_deref())?;
        }
        Commands::Inject { mode, env_file } => {
            handle_inject(&cli, mode, env_file)?;
        }
        Commands::Show { service } => {
            handle_show(&cli, service.as_deref())?;
        }
        Commands::Preset { command } => {
            handle_preset(&cli, command)?;
        }
    }

    Ok(())
}

fn get_project_path_str(cli: &Cli) -> Result<String> {
    Ok(cli
        .project_path
        .canonicalize()
        .with_context(|| {
            format!(
                "Failed to canonicalize project path: {}",
                cli.project_path.display()
            )
        })?
        .to_string_lossy()
        .to_string())
}

fn handle_assign(cli: &Cli, service: &str, preset: &Option<String>) -> Result<()> {
    let project_path_str = get_project_path_str(cli)?;

    let mut config = load_config(&cli.config)?;

    let assignments = ports::assign_port(
        &mut config,
        &project_path_str,
        service,
        preset,
        cli.force,
        cli.sequential,
        cli.check_ports,
    )?;

    save_config(&config, &cli.config)?;

    println!("Assigned ports for project: {project_path_str}");
    for (service, port) in &assignments {
        println!("  {service}: {port}");
    }

    Ok(())
}

fn handle_list(cli: &Cli) -> Result<()> {
    let project_path_str = get_project_path_str(cli)?;
    let config = load_config(&cli.config)?;

    if let Some(ports) = config.projects.get(&project_path_str) {
        println!("Port assignments for: {project_path_str}");
        for (service, port) in ports {
            println!("  {service}: {port}");
        }
    } else {
        println!("No port assignments found for: {project_path_str}");
    }

    Ok(())
}

fn handle_remove(cli: &Cli, service: Option<&str>) -> Result<()> {
    let project_path_str = get_project_path_str(cli)?;
    let mut config = load_config(&cli.config)?;

    if let Some(project_ports) = config.projects.get_mut(&project_path_str) {
        if service.is_none() {
            project_ports.clear();
            println!("Removed all port assignments for: {project_path_str}");
        } else {
            if let Some(service) = service {
                if project_ports.remove(service).is_some() {
                    println!("Removed port assignment for {service}: {project_path_str}");
                } else {
                    println!("No port assignment found for {service}: {project_path_str}");
                }
            }
        }

        if project_ports.is_empty() {
            config.projects.remove(&project_path_str);
        }
    } else {
        anyhow::bail!("No port assignments found for: {project_path_str}");
    }

    save_config(&config, &cli.config)?;

    Ok(())
}

fn handle_inject(cli: &Cli, mode_str: &str, env_file: &Path) -> Result<()> {
    let project_path_str = get_project_path_str(cli)?;
    let config = load_config(&cli.config)?;

    let assignments = config
        .projects
        .get(&project_path_str)
        .context(format!("No port assignments found for: {project_path_str}"))?;

    let mode: EnvMode = mode_str
        .parse()
        .context("Invalid mode. Must be one of: append, update, template")?;

    env::inject_to_env(env_file, assignments, mode)?;

    let env_file = match mode {
        EnvMode::Template => ".env.example",
        _ => ".env",
    };

    println!("Injected port assignments to {env_file} for project: {project_path_str}");
    for (service, port) in assignments {
        println!("  {service}: {port}");
    }

    Ok(())
}

fn handle_show(cli: &Cli, service: Option<&str>) -> Result<()> {
    let project_path_str = get_project_path_str(cli)?;
    let config = load_config(&cli.config)?;

    let ports = config
        .projects
        .get(&project_path_str)
        .context(format!("No port assignments found for: {project_path_str}"))?;

    if let Some(service) = service {
        if let Some(port) = ports.get(service) {
            println!("{service}: {port}");
        } else {
            anyhow::bail!(
                "No port assignment found for service '{service}' in project: {project_path_str}"
            );
        }
    } else {
        println!("Port assignments for: {project_path_str}");
        for (service, port) in ports {
            println!("  {service}: {port}");
        }
    }

    Ok(())
}

fn handle_preset(cli: &Cli, command: &cli::PresetCommand) -> Result<()> {
    use cli::PresetCommand;
    let mut config = load_config(&cli.config)?;

    match command {
        PresetCommand::Add {
            name,
            start,
            end,
            overwrite,
        } => {
            if start >= end {
                anyhow::bail!("Start port ({start}) must be less than end port ({end})");
            }

            let range = *start..*end;
            let old_range = config.presets.insert(name.clone(), range.clone());

            if let Some(old) = &old_range
                && !overwrite
            {
                anyhow::bail!(
                    "Preset for '{name}' already exists: {}..{}",
                    old.start,
                    old.end
                );
            }

            save_config(&config, &cli.config)?;

            if let Some(old) = old_range {
                println!(
                    "Updated preset for '{name}': {}..{} -> {}..{}",
                    old.start, old.end, range.start, range.end
                );
            } else {
                println!("Added preset for '{name}': {}..{}", range.start, range.end);
            }
        }
        PresetCommand::Remove { name } => {
            if config.presets.remove(name).is_some() {
                save_config(&config, &cli.config)?;
                println!("Removed preset for '{name}'");
            } else {
                anyhow::bail!("No preset found for service '{name}'");
            }
        }
        PresetCommand::List => {
            if config.presets.is_empty() {
                println!("No presets configured");
            } else {
                println!("Port range presets:");
                let mut presets: Vec<_> = config.presets.iter().collect();
                presets.sort_by_key(|(name, _)| *name);
                for (name, range) in presets {
                    println!("  {name}: {}..{}", range.start, range.end);
                }
            }
        }
    }

    Ok(())
}
