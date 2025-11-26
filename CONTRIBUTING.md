# Contributing to Port Assigner

Thank you for your interest in contributing to Port Assigner! This document provides guidelines and instructions for contributing.

## Code of Conduct

- Be respectful and considerate of others
- Welcome newcomers and help them get started
- Focus on constructive feedback
- Be open to different perspectives and ideas

## Getting Started

### Prerequisites

- Rust 1.70 or later (edition 2024)
- Cargo (comes with Rust)
- Git

### Setting Up Development Environment

1. Fork the repository
2. Clone your fork:
   ```bash
   git clone https://github.com/your-username/pa.git
   cd pa
   ```

3. Build the project:
   ```bash
   cargo build
   ```

4. Run tests:
   ```bash
   cargo test
   ```

## Development Workflow

### Making Changes

1. Create a new branch for your feature or bugfix:
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/your-bugfix-name
   ```

2. Make your changes following the coding standards below

3. Test your changes:
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

4. Commit your changes with clear, descriptive commit messages

5. Push to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

6. Create a Pull Request on GitHub

### Commit Message Guidelines

- Use clear, descriptive commit messages
- Start with a verb in imperative mood (e.g., "Add", "Fix", "Update")
- Keep the first line under 72 characters
- Add more details in the body if needed

Examples:
```
Add support for custom port range configuration
Fix port conflict detection for sequential assignment
Update README with new use case examples
```

## Coding Standards

### Rust Style

- Follow Rust standard formatting: run `cargo fmt` before committing
- Use `cargo clippy` to catch common issues and improve code quality
- Prefer `anyhow::Result` for error handling
- Use `#[doc=""]` attributes for CLI help text (not regular comments)
- Keep functions focused and small
- Add documentation comments for public APIs

### Code Organization

- Keep modules focused on a single responsibility
- Place related functionality together
- Use meaningful variable and function names
- Add comments for complex logic

### Error Handling

- Use `anyhow::Context` for adding context to errors
- Provide helpful error messages to users
- Handle edge cases gracefully

### Testing

- Write unit tests for core functionality
- Test edge cases and error conditions
- Ensure tests are deterministic and don't depend on external state

## Project Structure

```
pa/
├── src/
│   ├── main.rs          # Entry point and command routing
│   ├── cli.rs           # CLI argument definitions
│   ├── models.rs         # Data structures and serialization
│   ├── storage.rs        # JSON file operations
│   ├── ports.rs          # Port assignment logic
│   └── env.rs            # .env file manipulation
├── Cargo.toml
├── README.md
└── CONTRIBUTING.md
```

## Areas for Contribution

### Features

- Additional service types and port ranges
- Port range validation and conflict detection
- Integration with other development tools
- Configuration file migration tools
- Better error messages and user feedback

### Bug Fixes

- Port detection accuracy improvements
- Path handling edge cases
- Cross-platform compatibility issues
- Performance optimizations

### Documentation

- More usage examples
- Tutorials and guides
- API documentation improvements
- Translation of documentation

### Testing

- Increase test coverage
- Integration tests
- End-to-end tests
- Performance benchmarks

## Pull Request Process

1. Ensure your code follows the coding standards
2. Update documentation if you've changed functionality
3. Add tests for new features
4. Ensure all tests pass
5. Update CHANGELOG.md if applicable
6. Create a clear PR description explaining:
   - What changes you made
   - Why you made them
   - How to test the changes

### PR Review

- PRs will be reviewed for code quality, functionality, and adherence to standards
- Address review feedback promptly
- Be open to suggestions and improvements
- Keep PRs focused and reasonably sized

## Reporting Issues

### Bug Reports

When reporting bugs, please include:

- Description of the issue
- Steps to reproduce
- Expected behavior
- Actual behavior
- Environment details (OS, Rust version, etc.)
- Relevant error messages or logs

### Feature Requests

For feature requests, please include:

- Description of the feature
- Use case or motivation
- Proposed implementation approach (if you have one)
- Any alternatives considered

## Questions?

If you have questions about contributing, feel free to:

- Open an issue for discussion
- Ask in discussions (if available)
- Reach out to maintainers

## Recognition

Contributors will be recognized in:
- CONTRIBUTORS.md (if maintained)
- Release notes
- Project documentation

Thank you for contributing to Port Assigner!

