use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Alias for a [`std::result::Result`] with the error type set to [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Error code of [`Error::Unsupported`].
pub const UNSUPPORTED: &str = "UNSUPPORTED";

/// Errors returned by the Play Games plugin.
///
/// Across the IPC boundary an error is serialized as `{ "code": string | null, "message": string }`,
/// the same shape the Kotlin implementation rejects with. Codes:
///
/// - `UNSUPPORTED`: not running on Android.
/// - `NOT_CONFIGURED`: the app has no Play Games project ID (see the README).
/// - `NOT_AUTHENTICATED`: the player is not signed in to Play Games.
/// - `NO_ACTIVITY`: a Play Games screen could not be started.
/// - `PLAY_GAMES`: the Play Games SDK returned an error (unknown ID, network, ...).
/// - `INVALID_ARGUMENT`: an argument was rejected before reaching Play Games.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
  /// Play Games is only available on Android. Every command returns this on other platforms.
  #[error("Google Play Games is only available on Android")]
  Unsupported,
  /// The Kotlin implementation rejected the call or could not be reached.
  #[cfg(target_os = "android")]
  #[error(transparent)]
  PluginInvoke(#[from] tauri::plugin::mobile::PluginInvokeError),
}

impl Error {
  /// The machine-readable error code, e.g. `UNSUPPORTED` or `NOT_AUTHENTICATED`, when known.
  pub fn code(&self) -> Option<&str> {
    match self {
      Self::Unsupported => Some(UNSUPPORTED),
      #[cfg(target_os = "android")]
      Self::PluginInvoke(tauri::plugin::mobile::PluginInvokeError::InvokeRejected(response)) => {
        response.code.as_deref()
      }
      #[cfg(target_os = "android")]
      Self::PluginInvoke(_) => None,
    }
  }
}

impl Serialize for Error {
  fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct("Error", 2)?;
    state.serialize_field("code", &self.code())?;
    state.serialize_field("message", &self.to_string())?;
    state.end()
  }
}
