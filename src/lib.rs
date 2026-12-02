//! Google Play Games Services (v2) for Tauri apps: sign-in, leaderboard scores, achievements and
//! the Play Games leaderboard and achievement screens.
//!
//! The implementation is Kotlin (`android/`) and only runs on **Android**. On every other platform
//! the plugin still registers, so one codebase can ship everywhere, but every command and every
//! [`PlayGames`] method fails with [`Error::Unsupported`] (error code `UNSUPPORTED`).
//!
//! # Setup
//!
//! ```rust,ignore
//! tauri::Builder::default()
//!   .plugin(tauri_plugin_play_games_services::init())
//!   .run(tauri::generate_context!())
//!   .expect("error while running tauri application");
//! ```
//!
//! Then allow the commands in a capability (`"play-games-services:default"`) and put the Play Games
//! project ID in the Android app's manifest. Until it is there (or while it is the `0000000000`
//! placeholder) the plugin never touches the Play Games SDK: sign-in resolves
//! `{ authenticated: false, configured: false }` and the other commands fail with
//! `NOT_CONFIGURED`. See the README for the Play Console setup.
//!
//! # From Rust
//!
//! ```rust,ignore
//! use tauri_plugin_play_games_services::PlayGamesExt;
//!
//! async fn on_game_over<R: tauri::Runtime>(app: tauri::AppHandle<R>, score: i64) {
//!   let play_games = app.play_games();
//!   if play_games.authenticate(false).await.is_ok_and(|state| state.authenticated) {
//!     let _ = play_games.submit_score("CgkIxxxxxxxxxxEAIQAQ", score, None).await;
//!   }
//! }
//! ```

use tauri::{
  Manager, Runtime,
  plugin::{Builder, TauriPlugin},
};

#[cfg(not(target_os = "android"))]
mod commands;
mod error;
#[cfg(target_os = "android")]
mod mobile;
mod models;
#[cfg(not(target_os = "android"))]
mod unsupported;

pub use error::{Error, Result, UNSUPPORTED};
pub use models::*;

#[cfg(target_os = "android")]
pub use mobile::PlayGames;
#[cfg(not(target_os = "android"))]
pub use unsupported::PlayGames;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`], [`tauri::WebviewWindow`] and any other
/// [`Manager`] to access the Play Games APIs.
pub trait PlayGamesExt<R: Runtime> {
  /// The plugin's Play Games API. Panics if the plugin was not registered with [`init`].
  fn play_games(&self) -> &PlayGames<R>;
}

impl<R: Runtime, T: Manager<R>> PlayGamesExt<R> for T {
  fn play_games(&self) -> &PlayGames<R> {
    self.state::<PlayGames<R>>().inner()
  }
}

/// Initializes the plugin. Register it with [`tauri::Builder::plugin`].
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  let builder = Builder::new("play-games-services");
  // On Android the commands have no Rust handler: Tauri forwards them to the Kotlin plugin.
  #[cfg(not(target_os = "android"))]
  let builder = builder.invoke_handler(tauri::generate_handler![
    commands::authenticate,
    commands::is_authenticated,
    commands::submit_score,
    commands::unlock_achievement,
    commands::report_achievement,
    commands::increment_achievement,
    commands::show_leaderboards,
    commands::show_achievements,
    commands::show_dashboard,
  ]);
  builder
    .setup(|app, api| {
      #[cfg(target_os = "android")]
      let play_games = mobile::init(app, api)?;
      #[cfg(not(target_os = "android"))]
      let play_games = unsupported::init(app, api)?;
      app.manage(play_games);
      Ok(())
    })
    .build()
}
