//! Android: every call is forwarded to the Kotlin plugin
//! (android/src/main/java/io/github/shbmx/playgames/PlayGamesPlugin.kt).

use serde::{
  Serialize,
  de::{DeserializeOwned, IgnoredAny},
};
use tauri::{
  AppHandle, Runtime,
  plugin::{PluginApi, PluginHandle},
};

use crate::{
  AchievementState, AuthState, Result, ScreenClosed,
  models::{
    AchievementRequest, AuthenticateRequest, IncrementAchievementRequest, ReportAchievementRequest,
    ShowLeaderboardsRequest, SubmitScoreRequest,
  },
};

const PLUGIN_IDENTIFIER: &str = "io.github.shbmx.playgames";

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> Result<PlayGames<R>> {
  let handle = api.register_android_plugin(PLUGIN_IDENTIFIER, "PlayGamesPlugin")?;
  Ok(PlayGames(handle))
}

/// Access to the Play Games APIs. Get it with [`PlayGamesExt::play_games`](crate::PlayGamesExt::play_games).
pub struct PlayGames<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> PlayGames<R> {
  /// Signs the player in. With `interactive` false no UI is shown: it reports the automatic
  /// sign-in Play Games does at launch. With it true the Play Games sign-in screen may be shown.
  /// Never fails because the player declined: that resolves `authenticated: false`.
  pub async fn authenticate(&self, interactive: bool) -> Result<AuthState> {
    self
      .call("authenticate", AuthenticateRequest { interactive })
      .await
  }

  /// The player's sign-in state, without starting a sign-in.
  pub async fn is_authenticated(&self) -> Result<AuthState> {
    self.call("isAuthenticated", ()).await
  }

  /// Submits a score to a leaderboard. Fails with `NOT_AUTHENTICATED` when signed out.
  pub async fn submit_score(
    &self,
    leaderboard_id: impl Into<String>,
    score: i64,
    score_tag: Option<String>,
  ) -> Result<()> {
    let request = SubmitScoreRequest {
      leaderboard_id: leaderboard_id.into(),
      score,
      score_tag,
    };
    let _: IgnoredAny = self.call("submitScore", request).await?;
    Ok(())
  }

  /// Unlocks a standard achievement.
  pub async fn unlock_achievement(
    &self,
    achievement_id: impl Into<String>,
  ) -> Result<AchievementState> {
    let request = AchievementRequest {
      achievement_id: achievement_id.into(),
    };
    self.call("unlockAchievement", request).await
  }

  /// Game Center–style progress: `100` unlocks the achievement; less does nothing.
  pub async fn report_achievement(
    &self,
    achievement_id: impl Into<String>,
    percent: f64,
  ) -> Result<AchievementState> {
    let request = ReportAchievementRequest {
      achievement_id: achievement_id.into(),
      percent,
    };
    self.call("reportAchievement", request).await
  }

  /// Adds `steps` to an incremental achievement.
  pub async fn increment_achievement(
    &self,
    achievement_id: impl Into<String>,
    steps: i32,
  ) -> Result<AchievementState> {
    let request = IncrementAchievementRequest {
      achievement_id: achievement_id.into(),
      steps,
    };
    self.call("incrementAchievement", request).await
  }

  /// Shows one leaderboard, or all of them when `leaderboard_id` is `None`. Resolves when the
  /// player closes the screen.
  pub async fn show_leaderboards(&self, leaderboard_id: Option<String>) -> Result<ScreenClosed> {
    self
      .call(
        "showLeaderboards",
        ShowLeaderboardsRequest { leaderboard_id },
      )
      .await
  }

  /// Shows the achievements. Resolves when the player closes the screen.
  pub async fn show_achievements(&self) -> Result<ScreenClosed> {
    self.call("showAchievements", ()).await
  }

  /// Shows all leaderboards, the closest Play Games has to Game Center's dashboard.
  pub async fn show_dashboard(&self) -> Result<ScreenClosed> {
    self.call("showDashboard", ()).await
  }

  async fn call<T: DeserializeOwned>(&self, command: &str, payload: impl Serialize) -> Result<T> {
    Ok(self.0.run_mobile_plugin_async(command, payload).await?)
  }
}
