# Changelog

All notable changes to this project are documented in this file. This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]


## [0.2.0] - 2026-12-06

### Added

- Create a private Rust Cloudflare Worker that consumes notification queue events, persists scoped in-app notifications, exposes a private manager service API, and optionally sends administrative email notifications.
- Add D1 schema, delivery status tracking, health endpoints, and queue retry/dead-letter handling.

## [0.1.0] - 2026-12-05

### Added

- Initial public release.

[Unreleased]: https://github.com/lbenicio/worker-notifications/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/lbenicio/worker-notifications/releases/tag/v0.1.0
