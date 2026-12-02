# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-02

### Added

- Android support on Google Play Games Services v2 (`play-services-games-v2` 22.1.0):
  `authenticate` (quiet or interactive), `is_authenticated`, `submit_score` (with optional score
  tag), `unlock_achievement`, `increment_achievement`, `report_achievement` (Game Center–style
  percentage), `show_leaderboards`, `show_achievements` and `show_dashboard`.
- The Play Games project ID is read from the app's `com.google.android.gms.games.APP_ID`
  manifest entry. While it is missing or the `0000000000` placeholder, the SDK is never
  initialized: sign-in reports `configured: false` and other calls reject with `NOT_CONFIGURED`.
- Typed Rust API through `PlayGamesExt::play_games()`.
- JavaScript/TypeScript bindings: `tauri-plugin-play-games-services-api`, with `PlayGamesError` codes.
- Default permission set and per-command permissions.
- Every other platform rejects each command with the `UNSUPPORTED` error code.

[0.1.0]: https://github.com/shbmx/tauri-plugin-play-games-services/releases/tag/v0.1.0
