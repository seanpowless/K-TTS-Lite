# Contributing to Kemosabe TTS Lite

Thank you for your interest in contributing to Kemosabe TTS Lite! This document provides guidelines for contributing to the project.

## Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Focus on what's best for the community
- Show empathy towards others

## How to Contribute

### Reporting Bugs

Before creating a bug report:
1. Check existing issues to avoid duplicates
2. Collect relevant information (OS version, logs, steps to reproduce)

When creating a bug report, include:
- Clear, descriptive title
- Detailed steps to reproduce
- Expected vs actual behavior
- System information (Windows version, RAM, etc.)
- Relevant logs from `C:\ProgramData\KemosabeTTSLite\logs\`

### Suggesting Features

Feature requests are welcome! Please:
1. Check if the feature has already been suggested
2. Describe the problem you're trying to solve
3. Explain your proposed solution
4. Consider how it fits with the "Lite" philosophy (simple, minimal)

### Pull Requests

1. **Fork** the repository
2. **Create** a feature branch:
   ```bash
   git checkout -b feature/amazing-feature
   ```
3. **Make** your changes
4. **Test** thoroughly:
   ```bash
   cargo test --workspace
   cargo build --release
   ```
5. **Commit** with clear messages:
   ```bash
   git commit -m "Add amazing feature"
   ```
6. **Push** to your fork:
   ```bash
   git push origin feature/amazing-feature
   ```
7. **Open** a Pull Request

### Development Setup

1. Install prerequisites:
   - Rust 1.70+ (https://rustup.rs/)
   - Python 3.9+
   - Visual Studio Build Tools
   - Git

2. Clone and build:
   ```bash
   git clone https://github.com/your-org/K-TTS-Lite.git
   cd K-TTS-Lite
   cargo build
   ```

3. Setup Python environment:
   ```bash
   cd python
   python setup.py
   ```

4. Run in development mode:
   ```bash
   cargo run --bin kemosabe-tts-lite-service -- run
   ```

### Code Style

**Rust:**
- Follow `rustfmt` formatting:
  ```bash
  cargo fmt
  ```
- Follow Clippy lints:
  ```bash
  cargo clippy -- -D warnings
  ```
- Use meaningful variable names
- Add comments for complex logic
- Write tests for new functionality

**Python:**
- Follow PEP 8
- Use type hints where appropriate
- Add docstrings to functions
- Keep functions focused and small

**JavaScript:**
- Use 2-space indentation
- Use `const` and `let`, not `var`
- Add JSDoc comments for functions
- Follow modern ES6+ practices

### Testing

Before submitting a PR:

1. **Rust tests:**
   ```bash
   cargo test --workspace
   ```

2. **Build check:**
   ```bash
   cargo build --release
   ```

3. **Manual testing:**
   - Test service installation
   - Test CLI commands
   - Test HTTP API endpoints
   - Test browser extension

4. **Integration testing:**
   - Test end-to-end workflow
   - Verify service auto-start
   - Check error handling

### Documentation

- Update README.md if adding features
- Add inline code comments for complex logic
- Update API documentation if changing endpoints
- Include examples for new functionality

## Project Philosophy

Kemosabe TTS Lite is designed to be:

- **Simple**: One voice, straightforward API
- **Fast**: Quick startup, low latency
- **Reliable**: Solid error handling, good logging
- **Minimal**: No unnecessary features or complexity
- **Professional**: Clean code, good UX

Keep this philosophy in mind when contributing.

## Questions?

If you have questions about contributing:
- Open a GitHub Discussion
- Check existing documentation
- Reach out to maintainers

## Recognition

Contributors will be:
- Listed in release notes
- Acknowledged in the README (for significant contributions)
- Appreciated by the community!

Thank you for helping make Kemosabe TTS Lite better! 🎉
