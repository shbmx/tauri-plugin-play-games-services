// The commands are implemented in Kotlin (android/src). This generates their permissions and,
// when targeting Android, adds the Gradle module to the app's build.
const COMMANDS: &[&str] = &[
  "authenticate",
  "is_authenticated",
  "submit_score",
  "unlock_achievement",
  "report_achievement",
  "increment_achievement",
  "show_leaderboards",
  "show_achievements",
  "show_dashboard",
];

fn main() {
  let result = tauri_plugin::Builder::new(COMMANDS)
    .android_path("android")
    .try_build();

  // docs.rs mounts the sources read-only, so the Android build step can fail there; it is
  // irrelevant to the documentation. `cfg(docsrs)` does not reach build scripts, hence the env var.
  if std::env::var_os("DOCS_RS").is_none() {
    result.unwrap();
  }
}
