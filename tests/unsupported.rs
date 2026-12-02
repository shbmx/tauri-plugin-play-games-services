//! On every platform but Android the Rust API returns `Error::Unsupported`, which crosses the IPC
//! boundary as `{ code: "UNSUPPORTED", message }`. These tests run on the host.
//! (The command handlers only forward to this API, so they behave the same.)
#![cfg(not(target_os = "android"))]

use serde_json::json;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri_plugin_play_games_services::{Error, PlayGamesExt, UNSUPPORTED};

fn app() -> tauri::App<MockRuntime> {
  mock_builder()
    .plugin(tauri_plugin_play_games_services::init())
    .build(mock_context(noop_assets()))
    .expect("failed to build app")
}

#[test]
fn rust_api_returns_unsupported() {
  let app = app();
  let play_games = app.play_games();
  let errors = tauri::async_runtime::block_on(async {
    [
      play_games.authenticate(false).await.err(),
      play_games.is_authenticated().await.err(),
      play_games.submit_score("board", 1, None).await.err(),
      play_games.unlock_achievement("a").await.err(),
      play_games.report_achievement("a", 100.0).await.err(),
      play_games.increment_achievement("a", 1).await.err(),
      play_games.show_leaderboards(None).await.err(),
      play_games.show_achievements().await.err(),
      play_games.show_dashboard().await.err(),
    ]
  });
  for error in errors {
    let error = error.expect("call should fail off Android");
    assert!(matches!(error, Error::Unsupported));
    assert_eq!(error.code(), Some(UNSUPPORTED));
  }
}

#[test]
fn error_serializes_with_code_and_message() {
  let value = serde_json::to_value(Error::Unsupported).unwrap();
  assert_eq!(
    value,
    json!({ "code": "UNSUPPORTED", "message": "Google Play Games is only available on Android" })
  );
}
