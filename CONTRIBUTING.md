# Contributing to RetroView

We welcome contributions to RetroView! This document provides guidelines for contributing to the project.

## Code of Conduct

This project follows a simple code of conduct: be respectful, constructive, and collaborative.

## Development Setup

1. **Fork the repository**
   ```bash
   git clone https://github.com/your-username/RetroViewLT.git
   cd RetroViewLT
   ```

2. **Install Rust** (if not already installed)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup update stable
   ```

3. **Build and test**
   ```bash
   cargo build
   cargo test
   cargo build --release
   ```

## Development Guidelines

### Performance First

RetroView is optimized for 60 FPS performance. All contributions must maintain or improve performance:

- Profile your changes with `cargo bench` or `perf`
- Ensure frame times stay under 16.67ms
- Keep memory allocations minimal in render loops
- Pre-compute expensive calculations where possible

### Code Quality

- **Format**: Use `cargo fmt` before committing
- **Lint**: Run `cargo clippy -- -D warnings` and fix all warnings
- **Test**: Add tests for new functionality
- **Document**: Add documentation for public APIs

### Architecture Principles

1. **Lean Core**: Keep the codebase minimal and focused
2. **Mathematical Purity**: Effects should be based on mathematical transformations
3. **Single Responsibility**: Each module should have one clear purpose
4. **Performance**: Optimize for 60 FPS throughout

## Contribution Process

1. **Create an Issue**: For significant changes, create an issue first to discuss the approach
2. **Branch**: Create a feature branch from `main`
3. **Develop**: Make your changes following the guidelines above
4. **Test**: Ensure all tests pass and performance targets are met
5. **Document**: Update documentation if needed
6. **Submit**: Create a pull request with a clear description

## Types of Contributions

### Bug Fixes
- Always welcome
- Include reproduction steps
- Add tests to prevent regression

### Performance Improvements
- Highly valued
- Include benchmarks showing improvement
- Ensure no functionality is lost

### New Visual Effects
- Must maintain 60 FPS performance
- Should be mathematically elegant
- Must integrate with existing audio mapping

### Documentation
- Improvements to README, API docs, or code comments
- Examples and tutorials

### Platform Support
- Cross-platform compatibility improvements
- Platform-specific optimizations

## Code Style

### Rust Conventions
- Follow standard Rust naming conventions
- Use `cargo fmt` with default settings
- Prefer explicit types when they aid clarity

### Performance Guidelines
- Avoid allocations in render loops
- Use `const` for compile-time constants
- Prefer `&` references over owned values where possible
- Use SIMD operations where beneficial

### Error Handling
- Use the project's `RetroViewError` type
- Provide helpful error messages
- Fail gracefully with fallbacks where possible

## Testing

### Unit Tests
```bash
cargo test
```

### Performance Tests
```bash
cargo test --release performance_tests
```

### Cross-Platform Testing
Test on multiple platforms when possible:
- Linux (primary development platform)
- Windows
- macOS

## Documentation

### API Documentation
```bash
cargo doc --open
```

### README Updates
Keep the README current with any new features or changed requirements.

### Examples
Include usage examples for new features.

## Release Process

Releases follow semantic versioning:
- Major (X.0.0): Breaking changes
- Minor (0.X.0): New features, backward compatible
- Patch (0.0.X): Bug fixes

## Performance Benchmarks

Contributions should maintain or improve these targets:

| Metric | Target | Current |
|--------|--------|---------|
| Frame Rate | 60 FPS | 60+ FPS |
| Memory Usage | <50MB | ~35MB |
| CPU Usage | <25% | ~20% |
| Binary Size | <10MB | 1.5MB |
| Startup Time | <100ms | ~80ms |

## Questions?

- Open an issue for questions about contributing
- Check existing issues for similar questions
- Review the README for basic usage information

Thank you for contributing to RetroView!