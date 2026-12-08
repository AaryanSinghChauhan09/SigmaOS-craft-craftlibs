# Changelog

## Unreleased

### Added
- Real craft shared-libraries implementation replacing the ComponentRegistry
  template stub: content-hash asset library (`asset.rs`) with XDG-state JSON
  persistence, sRGB/HSL color math with WCAG contrast (`color.rs`), and
  Point/Rect/Transform2 + cubic-Bezier geometry (`geom.rs`).
- Working CLI: `asset add/list/tag/dupes`, `color hsl/mix/contrast`,
  `geom bezier/bezier-len`.
- 19 AAA tests; clippy `-D warnings` and rustfmt clean.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS SigmaOS-craft-craftlibs component
