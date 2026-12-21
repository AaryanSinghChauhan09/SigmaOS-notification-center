# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `fdbe616`)
- Add SECURITY.md (2026-12-02, `837ea92`)
- Add docs directory (2026-12-02, `b677794`)
- Add CHANGELOG.md (2026-12-02, `769530d`)
- Add CI workflow and normalize formatting (2026-11-30, `1fa5dd2`)
- enhance notification center with priorities and comprehensive CLI (2026-11-30, `787065a`)
- initial notification-center implementation (2026-11-30, `6bf2983`)
- Add Wiki documentation link to README (2026-11-24, `f4071e9`)
- Add AGENTS.md and COMPONENT.tomL (2026-11-23, `dd35725`)
- Add notification center plugin (2026-07-25, `f5941db`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `4d8e01a`)

### Changed

- Write notification state atomically with owner-only permissions (2026-12-02, `9a50a0e`)
- Remove build artifacts from tracking and ignore target/ (2026-11-30, `4663b3c`)
- standardize to GPL-3.0-or-later (2026-11-30, `9ee0456`)
- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `81135c1`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `a90df35`)
- SigmaOS fork branding (2026-11-23, `1146f1f`)
- Limit plugin to notification center widget (2026-07-25, `988e5d4`)
