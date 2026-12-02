//! Every platform but Android: Play Games is unavailable and every call returns
//! [`Error::Unsupported`](crate::Error::Unsupported).

use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, plugin::PluginApi};

use crate::{AchievementState, AuthState, Error, Result, ScreenClosed};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> Result<PlayGames<R>> {
  Ok(PlayGames(app.clone()))
}

/// Access to the Play Games APIs. Get it with [`PlayGamesExt::play_games`](crate::PlayGamesExt::play_games).
///
/// On this platform every method returns [`Error::Unsupported`].
pub struct PlayGames<R: Runtime>(#[allow(dead_code)] AppHandle<R>);

impl<R: Runtime> PlayGames<R> {
  /// Signs the player in. See the Android documentation of this method.
  pub async fn authenticate(&self, _interactive: bool) -> Result<AuthState> {
    Err(Error::Unsupported)
  }

  /// The player's sign-in state.
  pub async fn is_authenticated(&self) -> Result<AuthState> {
    Err(Error::Unsupported)
  }

  /// Submits a score to a leaderboard.
  pub async fn submit_score(
    &self,
    _leaderboard_id: impl Into<String>,
    _score: i64,
    _score_tag: Option<String>,
  ) -> Result<()> {
    Err(Error::Unsupported)
  }

  /// Unlocks a standard achievement.
  pub async fn unlock_achievement(
    &self,
    _achievement_id: impl Into<String>,
  ) -> Result<AchievementState> {
    Err(Error::Unsupported)
  }

  /// Game Center–style progress: `100` unlocks the achievement.
  pub async fn report_achievement(
    &self,
    _achievement_id: impl Into<String>,
    _percent: f64,
  ) -> Result<AchievementState> {
    Err(Error::Unsupported)
  }

  /// Adds steps to an incremental achievement.
  pub async fn increment_achievement(
    &self,
    _achievement_id: impl Into<String>,
    _steps: i32,
  ) -> Result<AchievementState> {
    Err(Error::Unsupported)
  }

  /// Shows one leaderboard, or all of them.
  pub async fn show_leaderboards(&self, _leaderboard_id: Option<String>) -> Result<ScreenClosed> {
    Err(Error::Unsupported)
  }

  /// Shows the achievements.
  pub async fn show_achievements(&self) -> Result<ScreenClosed> {
    Err(Error::Unsupported)
  }

  /// Shows all leaderboards.
  pub async fn show_dashboard(&self) -> Result<ScreenClosed> {
    Err(Error::Unsupported)
  }
}
