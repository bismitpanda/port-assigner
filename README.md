# Port Assigner

A professional CLI tool for managing port assignments across multiple projects. Keep your development environment organized by assigning unique ports to each project and service, preventing conflicts and maintaining separate session tokens.

## Features

- **Multiple Services per Project**: Assign ports for different services (Next.js, databases, Redis, Hono, Python, etc.) within a single project
- **Port Ranges**: Define port ranges for different service types (e.g., 30000-35000 for Next.js, 50000-55000 for databases)
- **Port Conflict Detection**: Automatically check if ports are already in use before assigning
- **Sequential Assignment**: Optionally assign the next available port in a range
- **Force Overwrite**: Overwrite existing port assignments when needed
- **Environment File Injection**: Automatically inject port assignments into `.env` files
- **JSON Storage**: All configurations stored in a simple JSON format

## Installation

### From Source

```bash
git clone <repository-url>
cd pa
cargo build --release
```

The binary will be available at `target/release/pa`. You can add it to your PATH or create an alias.

### Using Cargo

```bash
cargo install --path .
```

## Quick Start

### Assign Ports to a Project

```bash
# Assign a port for a service (defaults to "default" service)
pa assign --service next

# Assign using a preset
pa assign --service next --preset nextjs

# Use sequential assignment to find next available port
pa assign --service next --sequential

# Force overwrite existing assignments
pa assign --service next --force

# Aliases: add, new
pa add --service db
pa new --service redis
```

### List Port Assignments

```bash
# List ports for the current project (defaults to current directory)
pa list

# List ports for a specific project
pa list --project-path /path/to/my-project

# Alias: ls
pa ls
```

### Show Specific Assignment

```bash
# Show all ports for a project
pa show

# Show specific service port
pa show --service next

# Aliases: display, ls
pa display --service db
```

### Inject to .env File

```bash
# Update .env file (default mode)
pa inject

# Append to .env without overwriting existing values
pa inject --mode append

# Create/update .env.example template
pa inject --mode template

# Alias: insert
pa insert --mode update
```

### Remove Port Assignments

```bash
# Remove specific service
pa remove --service next

# Remove all services for a project (no --service flag)
pa remove

# Alias: rm
pa rm --service redis
```

## Port Range Presets

You can define port range presets for different services. If no preset is specified, ports default to the range 30000-35000.

### Managing Presets

```bash
# Add a preset
pa preset add --name nextjs --start 30000 --end 30500

# Add a preset with overwrite (overwrite existing)
pa preset add --name nextjs --start 30000 --end 30500 --overwrite

# Remove a preset
pa preset remove --name nextjs

# List all presets
pa preset list

# Aliases: preset add -> preset new, preset remove -> preset rm, preset list -> preset ls
pa preset new --name db --start 50000 --end 51000
pa preset rm --name db
pa preset ls
```

### Using Presets

When assigning ports, you can specify a preset to use:

```bash
# Assign port using a preset
pa assign --service next --preset nextjs
```

## Configuration File

By default, the configuration is stored at `~/.pa/config.json`. You can specify a custom location using the `--config` flag:

```bash
pa --config /custom/path/config.json assign /path/to/project next
```

### Configuration Format

```json
{
  "presets": {
    "nextjs": {"start": 30000, "end": 30500},
    "db": {"start": 50000, "end": 51000}
  },
  "projects": {
    "/absolute/path/to/project": {
      "next": 30000,
      "db": 50001
    }
  }
}
```

## Command Reference

### Global Flags

- `--config <path>`: Specify custom config file location
- `--force`: Overwrite existing port assignments (boolean flag, no value needed)
- `--sequential`: Assign next available port in range sequentially (boolean flag, no value needed)
- `--check-ports`: Check if ports are in use before assigning (boolean flag, no value needed)

### Commands

#### `assign [--service <service>] [--preset <preset>]`

Assign a port for a service in a project. Defaults to service "default" if not specified.

**Options:**
- `--service <service>`: Service name (default: "default")
- `--preset <preset>`: Optional preset name to use for port range

**Examples:**
```bash
pa assign --service next
pa assign --service next --preset nextjs
pa assign --service db --sequential
pa assign --service next --force
```

#### `list [--project-path <path>]`

List port assignments for a project. Defaults to current directory.

**Examples:**
```bash
pa list
pa list --project-path ./my-app
```

#### `show [--service <service>] [--project-path <path>]`

Show port assignments for a project, optionally filtered by service.

**Examples:**
```bash
pa show
pa show --service next
pa show --project-path ./my-app
```

#### `remove [--service <service>] [--project-path <path>]`

Remove port assignments. If no service is specified, removes all assignments for the project.

**Examples:**
```bash
pa remove --service next
pa remove --service db
pa remove
```

#### `inject [--mode <mode>] [--project-path <path>]`

Inject port assignments into `.env` file. Modes:
- `append`: Add new variables without overwriting existing ones
- `update`: Update existing variables, append new ones (default)
- `template`: Create or update `.env.example` file

**Examples:**
```bash
pa inject
pa inject --mode append
pa inject --mode template
```

#### `preset <command>`

Manage port range presets.

**Subcommands:**
- `add` (alias: `new`): Add a preset
  - `--name <name>`: Preset name
  - `--start <start>`: Start port (inclusive)
  - `--end <end>`: End port (exclusive)
  - `--overwrite`: Overwrite existing preset
- `remove` (alias: `rm`): Remove a preset
  - `--name <name>`: Preset name to remove
- `list` (alias: `ls`): List all presets

**Examples:**
```bash
pa preset add --name nextjs --start 30000 --end 30500
pa preset add --name db --start 50000 --end 51000 --overwrite
pa preset remove --name nextjs
pa preset list
```

## Environment Variable Format

When injecting to `.env` files, ports are stored as uppercase service names with `_PORT` suffix:

```
NEXT_PORT=33000
DB_PORT=50001
REDIS_PORT=60000
```

## Use Cases

### Separate Next.js Projects

Instead of all Next.js projects using port 3000, assign unique ports:

```bash
# First, create a preset for Next.js
pa preset add --name nextjs --start 30000 --end 30500

# Then assign ports to different projects
pa --project-path ~/projects/blog assign --service next --preset nextjs
pa --project-path ~/projects/dashboard assign --service next --preset nextjs
pa --project-path ~/projects/api assign --service next --preset nextjs
```

This keeps session tokens and cookies separate between projects.

### Full-Stack Project Setup

```bash
# Create presets for different services
pa preset add --name nextjs --start 30000 --end 30500
pa preset add --name db --start 50000 --end 51000
pa preset add --name redis --start 60000 --end 61000

# Assign ports for all services
pa --project-path ~/projects/my-app assign --service next --preset nextjs
pa --project-path ~/projects/my-app assign --service db --preset db
pa --project-path ~/projects/my-app assign --service redis --preset redis

# Inject to .env
pa --project-path ~/projects/my-app inject
```

### Development Workflow

```bash
# 1. Create presets for your services
pa preset add --name nextjs --start 30000 --end 30500
pa preset add --name db --start 50000 --end 51000

# 2. Assign ports when starting a new project
pa --project-path ./new-project assign --service next --preset nextjs
pa --project-path ./new-project assign --service db --preset db

# 3. Inject to .env
pa --project-path ./new-project inject

# 4. Check assignments later
pa --project-path ./new-project show

# 5. Update if needed
pa --project-path ./new-project assign --service next --force
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on contributing to this project.

## License

[Add your license here]

## Troubleshooting

### Port Already in Use

If you encounter port conflicts, use the `--sequential` flag to find the next available port:

```bash
pa assign --service next --sequential
```

### Configuration Not Found

The tool creates the config directory automatically. If you encounter issues, ensure you have write permissions to your home directory.

### Path Resolution

The tool uses canonical paths (absolute paths) for project identification. Make sure to use consistent paths when referencing the same project.

