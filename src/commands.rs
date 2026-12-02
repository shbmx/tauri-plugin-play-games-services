//! Rust command handlers, registered on every platform but Android so that calls reject with a
//! clear `UNSUPPORTED` error. On Android no handler is registered and Tauri forwards
//! `plugin:play-games-services|<command>` straight to the Kotlin plugin.

use tauri::{AppHandle, Runtime, command};

use crate::{AchievementState, AuthState, PlayGamesExt, Result, ScreenClosed};

#[command]
pub(crate) async fn authenticate<R: Runtime>(
  app: AppHandle<R>,
  interactive: Option<bool>,
) -> Result<AuthState> {
  let interactive = interactive.unwrap_or(false);
  app.play_games().authenticate(interactive).await
}

#[command]
pub(crate) async fn is_authenticated<R: Runtime>(app: AppHandle<R>) -> Result<AuthState> {
  app.play_games().is_authenticated().await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn submit_score<R: Runtime>(
  app: AppHandle<R>,
  leaderboard_id: String,
  score: i64,
  score_tag: Option<String>,
) -> Result<()> {
  app
    .play_games()
    .submit_score(leaderboard_id, score, score_tag)
    .await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn unlock_achievement<R: Runtime>(
  app: AppHandle<R>,
  achievement_id: String,
) -> Result<AchievementState> {
  app.play_games().unlock_achievement(achievement_id).await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn report_achievement<R: Runtime>(
  app: AppHandle<R>,
  achievement_id: String,
  percent: f64,
) -> Result<AchievementState> {
  app
    .play_games()
    .report_achievement(achievement_id, percent)
    .await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn increment_achievement<R: Runtime>(
  app: AppHandle<R>,
  achievement_id: String,
  steps: i32,
) -> Result<AchievementState> {
  app
    .play_games()
    .increment_achievement(achievement_id, steps)
    .await
}

#[command(rename_all = "camelCase")]
pub(crate) async fn show_leaderboards<R: Runtime>(
  app: AppHandle<R>,
  leaderboard_id: Option<String>,
) -> Result<ScreenClosed> {
  app.play_games().show_leaderboards(leaderboard_id).await
}

#[command]
pub(crate) async fn show_achievements<R: Runtime>(app: AppHandle<R>) -> Result<ScreenClosed> {
  app.play_games().show_achievements().await
}

#[command]
pub(crate) async fn show_dashboard<R: Runtime>(app: AppHandle<R>) -> Result<ScreenClosed> {
  app.play_games().show_dashboard().await
}
