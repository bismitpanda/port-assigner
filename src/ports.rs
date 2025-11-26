use crate::models::{Config, PortRange};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

pub fn check_port_in_use(port: u16) -> bool {
    match TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().unwrap(),
        Duration::from_millis(100),
    ) {
        Ok(_) => true,
        Err(_) => TcpListener::bind(format!("127.0.0.1:{port}")).is_err(),
    }
}

pub fn find_next_available_port(
    range: &PortRange,
    used_ports: &[u16],
    check_ports: bool,
) -> Result<u16> {
    for port in range.clone() {
        if used_ports.contains(&port) {
            continue;
        }

        if check_ports && check_port_in_use(port) {
            continue;
        }

        return Ok(port);
    }

    anyhow::bail!("No available ports in range {}-{}", range.start, range.end);
}

pub fn assign_port(
    config: &mut Config,
    project_path: &str,
    service: &str,
    preset: Option<&str>,
    force: bool,
    sequential: bool,
    check_ports: bool,
) -> Result<HashMap<String, u16>> {
    let mut used_ports: Vec<u16> = config
        .projects
        .values()
        .flat_map(|p| p.values())
        .copied()
        .collect();

    let project_ports = config.projects.entry(project_path.to_string()).or_default();

    let mut assignments = HashMap::new();

    if project_ports.contains_key(service) && !force {
        anyhow::bail!("Port already assigned for service: {service}");
    }

    let range = preset.as_ref().map_or_else(
        || 30000..35000,
        |&preset| config.presets.get(preset).cloned().unwrap_or(30000..35000),
    );

    let port = if sequential {
        find_next_available_port(&range, &used_ports, check_ports)
            .with_context(|| format!("Failed to find available port for service: {service}"))?
    } else {
        range.start
    };

    if let Some(&old_port) = project_ports.get(service) {
        used_ports.retain(|&p| p != old_port);
    }

    project_ports.insert(service.to_string(), port);
    used_ports.push(port);
    assignments.insert(service.to_string(), port);

    Ok(assignments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assign_port_default_range() {
        let mut config = Config::default();
        let result = assign_port(
            &mut config,
            "/test/project",
            "next",
            None,
            false,
            false,
            false,
        )
        .unwrap();

        assert_eq!(result.get("next"), Some(&30000));
        assert_eq!(
            config.projects.get("/test/project").unwrap().get("next"),
            Some(&30000)
        );
    }

    #[test]
    fn test_assign_port_with_preset() {
        let mut config = Config::default();
        config.presets.insert("nextjs".to_string(), 30000..30500);

        let result = assign_port(
            &mut config,
            "/test/project",
            "next",
            Some("nextjs"),
            false,
            false,
            false,
        )
        .unwrap();

        assert_eq!(result.get("next"), Some(&30000));
    }

    #[test]
    fn test_assign_port_force_overwrite() {
        let mut config = Config::default();
        config
            .projects
            .entry("/test/project".to_string())
            .or_default()
            .insert("next".to_string(), 30000);

        // Should fail without force
        let result = assign_port(
            &mut config,
            "/test/project",
            "next",
            None,
            false,
            false,
            false,
        );
        assert!(result.is_err());

        // Should succeed with force
        let result = assign_port(
            &mut config,
            "/test/project",
            "next",
            None,
            true,
            false,
            false,
        )
        .unwrap();
        assert_eq!(result.get("next"), Some(&30000));
    }

    #[test]
    fn test_assign_port_sequential() {
        let mut config = Config::default();
        config.presets.insert("test".to_string(), 30000..30005);

        // Assign first port
        assign_port(
            &mut config,
            "/test/project1",
            "service1",
            Some("test"),
            false,
            false,
            false,
        )
        .unwrap();

        // Assign second port sequentially
        let result = assign_port(
            &mut config,
            "/test/project2",
            "service2",
            Some("test"),
            false,
            true,
            false,
        )
        .unwrap();

        assert_eq!(result.get("service2"), Some(&30001));
    }

    #[test]
    fn test_find_next_available_port() {
        let range = 30000..30005;
        let used_ports = vec![30000, 30002];

        let port = find_next_available_port(&range, &used_ports, false).unwrap();
        assert_eq!(port, 30001);

        // All ports used
        let used_ports = vec![30000, 30001, 30002, 30003, 30004];
        let result = find_next_available_port(&range, &used_ports, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_assign_port_multiple_services() {
        let mut config = Config::default();

        assign_port(
            &mut config,
            "/test/project",
            "next",
            None,
            false,
            false,
            false,
        )
        .unwrap();

        assign_port(
            &mut config,
            "/test/project",
            "db",
            None,
            false,
            false,
            false,
        )
        .unwrap();

        let project = config.projects.get("/test/project").unwrap();
        assert_eq!(project.len(), 2);
        assert!(project.contains_key("next"));
        assert!(project.contains_key("db"));
    }

    #[test]
    fn test_find_next_available_port_with_check() {
        let range = 30000..30005;
        let used_ports = vec![30000, 30002];

        let port = find_next_available_port(&range, &used_ports, false).unwrap();
        assert_eq!(port, 30001);

        // FIXME: Probabilistic test
        let _ = find_next_available_port(&range, &used_ports, true);
    }
}
