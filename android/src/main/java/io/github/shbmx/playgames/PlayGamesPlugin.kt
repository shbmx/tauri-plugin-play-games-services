// Google Play Games Services (v2) for Tauri: sign-in, leaderboard scores, achievements and the
// Play Games screens. The web side calls these through `plugin:play-games-services|<command>`.
//
// The Play Games project ID comes from the app's manifest:
//   <meta-data android:name="com.google.android.gms.games.APP_ID"
//              android:value="@string/game_services_project_id" />
// While it is missing or a placeholder (all zeros), the SDK is never touched: sign-in resolves
// `{ authenticated: false, configured: false }` and every other command rejects NOT_CONFIGURED.

package io.github.shbmx.playgames

import android.app.Activity
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.android.gms.common.api.ApiException
import com.google.android.gms.common.api.CommonStatusCodes
import com.google.android.gms.games.GamesActivityResultCodes
import com.google.android.gms.games.PlayGames
import com.google.android.gms.games.PlayGamesSdk
import com.google.android.gms.tasks.Task

private const val TAG = "PlayGamesPlugin"
private const val APP_ID_KEY = "com.google.android.gms.games.APP_ID"

@InvokeArg
class AuthenticateArgs {
  /** True when the player asked for Play Games: the sign-in screen may be shown. */
  var interactive: Boolean = false
}

@InvokeArg
class SubmitScoreArgs {
  var leaderboardId: String = ""
  var score: Long = 0
  /** Optional score tag (URL-safe, at most 64 characters). */
  var scoreTag: String? = null
}

@InvokeArg
class AchievementArgs {
  var achievementId: String = ""
}

@InvokeArg
class ReportAchievementArgs {
  var achievementId: String = ""
  var percent: Double = 100.0
}

@InvokeArg
class IncrementAchievementArgs {
  var achievementId: String = ""
  var steps: Int = 1
}

@InvokeArg
class ShowLeaderboardsArgs {
  /** One leaderboard's screen; all leaderboards when absent. */
  var leaderboardId: String? = null
}

/** Thrown inside a command to reject it with a code. */
private class Rejection(val code: String, message: String) : Exception(message)

@TauriPlugin
class PlayGamesPlugin(private val activity: Activity) : Plugin(activity) {
  private val main = Handler(Looper.getMainLooper())

  /** The Play Games project ID from the manifest, or null while it is missing or a placeholder. */
  private val appId: String? by lazy { readAppId() }

  /** True once PlayGamesSdk.initialize succeeded. */
  @Volatile private var initialized = false

  override fun load(webView: WebView) {
    super.load(webView)
    if (appId == null) {
      Log.i(TAG, "No Play Games project ID in the manifest ($APP_ID_KEY): Play Games is off")
      return
    }
    onMain {
      try {
        PlayGamesSdk.initialize(activity.applicationContext)
        initialized = true
      } catch (e: Throwable) {
        Log.e(TAG, "PlayGamesSdk.initialize failed", e)
      }
    }
  }

  // Sign-in

  /**
   * Resolves `{ authenticated, configured }`. A quiet call never shows UI (it reports the
   * automatic sign-in Play Games does at launch); an interactive one may show the sign-in screen.
   * Never rejects.
   */
  @Command
  fun authenticate(invoke: Invoke) {
    val interactive = parse(invoke, AuthenticateArgs::class.java)?.interactive ?: false
    if (!initialized) return invoke.resolve(authState(false))
    onMain {
      val client = try {
        PlayGames.getGamesSignInClient(activity)
      } catch (e: Throwable) {
        Log.e(TAG, "No sign-in client", e)
        return@onMain invoke.resolve(authState(false))
      }
      client.isAuthenticated().addOnCompleteListener { check ->
        val signedIn = check.isSuccessful && check.result?.isAuthenticated == true
        if (signedIn || !interactive) return@addOnCompleteListener invoke.resolve(authState(signedIn))
        client.signIn().addOnCompleteListener { signIn ->
          invoke.resolve(authState(signIn.isSuccessful && signIn.result?.isAuthenticated == true))
        }
      }
    }
  }

  /** Resolves `{ authenticated, configured }`. Never rejects. */
  @Command
  fun isAuthenticated(invoke: Invoke) {
    if (!initialized) return invoke.resolve(authState(false))
    onMain {
      try {
        PlayGames.getGamesSignInClient(activity).isAuthenticated().addOnCompleteListener { check ->
          invoke.resolve(authState(check.isSuccessful && check.result?.isAuthenticated == true))
        }
      } catch (e: Throwable) {
        invoke.resolve(authState(false))
      }
    }
  }

  // Scores and achievements

  @Command
  fun submitScore(invoke: Invoke) {
    val args = parse(invoke, SubmitScoreArgs::class.java) ?: return
    if (args.leaderboardId.isBlank()) return invoke.reject("leaderboardId is required", "INVALID_ARGUMENT")
    run(invoke) {
      val client = PlayGames.getLeaderboardsClient(activity)
      val tag = args.scoreTag
      val task = if (tag == null) {
        client.submitScoreImmediate(args.leaderboardId, args.score)
      } else {
        client.submitScoreImmediate(args.leaderboardId, args.score, tag)
      }
      complete(invoke, task)
    }
  }

  @Command
  fun unlockAchievement(invoke: Invoke) {
    val args = parse(invoke, AchievementArgs::class.java) ?: return
    unlock(invoke, args.achievementId)
  }

  /**
   * Game Center–style progress: 100 (or more) unlocks the achievement; less resolves without
   * doing anything (use incrementAchievement for incremental achievements).
   */
  @Command
  fun reportAchievement(invoke: Invoke) {
    val args = parse(invoke, ReportAchievementArgs::class.java) ?: return
    if (args.achievementId.isBlank()) return invoke.reject("achievementId is required", "INVALID_ARGUMENT")
    if (args.percent.isNaN() || args.percent < 100.0) {
      if (!ready(invoke)) return
      return invoke.resolve(JSObject().put("unlocked", false))
    }
    unlock(invoke, args.achievementId)
  }

  @Command
  fun incrementAchievement(invoke: Invoke) {
    val args = parse(invoke, IncrementAchievementArgs::class.java) ?: return
    if (args.achievementId.isBlank()) return invoke.reject("achievementId is required", "INVALID_ARGUMENT")
    if (args.steps < 1) return invoke.reject("steps must be at least 1", "INVALID_ARGUMENT")
    run(invoke) {
      val task = PlayGames.getAchievementsClient(activity).incrementImmediate(args.achievementId, args.steps)
      task.addOnCompleteListener { done ->
        failure(done)?.let { return@addOnCompleteListener reject(invoke, it) }
        invoke.resolve(JSObject().put("unlocked", done.result == true))
      }
    }
  }

  private fun unlock(invoke: Invoke, achievementId: String) {
    if (achievementId.isBlank()) return invoke.reject("achievementId is required", "INVALID_ARGUMENT")
    run(invoke) {
      PlayGames.getAchievementsClient(activity).unlockImmediate(achievementId).addOnCompleteListener { done ->
        failure(done)?.let { return@addOnCompleteListener reject(invoke, it) }
        invoke.resolve(JSObject().put("unlocked", true))
      }
    }
  }

  // Play Games screens. Each resolves `{ signedOut }` once the player closes it.

  @Command
  fun showLeaderboards(invoke: Invoke) {
    val id = parse(invoke, ShowLeaderboardsArgs::class.java)?.leaderboardId?.takeIf { it.isNotBlank() }
    showScreen(invoke) {
      val client = PlayGames.getLeaderboardsClient(activity)
      if (id == null) client.allLeaderboardsIntent else client.getLeaderboardIntent(id)
    }
  }

  @Command
  fun showAchievements(invoke: Invoke) {
    showScreen(invoke) { PlayGames.getAchievementsClient(activity).achievementsIntent }
  }

  /** All leaderboards: the closest Play Games has to Game Center's dashboard. */
  @Command
  fun showDashboard(invoke: Invoke) {
    showScreen(invoke) { PlayGames.getLeaderboardsClient(activity).allLeaderboardsIntent }
  }

  private fun showScreen(invoke: Invoke, intent: () -> Task<Intent>) {
    run(invoke) {
      intent().addOnCompleteListener { task ->
        failure(task)?.let { return@addOnCompleteListener reject(invoke, it) }
        val screen = task.result ?: return@addOnCompleteListener invoke.reject("No Play Games screen", "PLAY_GAMES")
        try {
          startActivityForResult(invoke, screen, "screenClosed")
        } catch (e: Throwable) {
          invoke.reject("Could not open Play Games: ${e.message}", "NO_ACTIVITY")
        }
      }
    }
  }

  @ActivityCallback
  fun screenClosed(invoke: Invoke, result: ActivityResult) {
    // The player signed out from inside the Play Games screen.
    val signedOut = result.resultCode == GamesActivityResultCodes.RESULT_RECONNECT_REQUIRED
    invoke.resolve(JSObject().put("signedOut", signedOut))
  }

  // Helpers

  private fun authState(authenticated: Boolean): JSObject =
    JSObject().put("authenticated", authenticated).put("configured", initialized)

  /** Rejects and returns false when Play Games is not set up. */
  private fun ready(invoke: Invoke): Boolean {
    if (initialized) return true
    invoke.reject("Play Games is not configured (missing $APP_ID_KEY)", "NOT_CONFIGURED")
    return false
  }

  /** Runs [block] on the main thread once Play Games is ready; anything it throws rejects the call. */
  private fun run(invoke: Invoke, block: () -> Unit) {
    if (!ready(invoke)) return
    onMain {
      try {
        block()
      } catch (e: Rejection) {
        invoke.reject(e.message, e.code)
      } catch (e: Throwable) {
        Log.e(TAG, "Play Games call failed", e)
        invoke.reject(e.message ?: "Play Games call failed", "PLAY_GAMES")
      }
    }
  }

  private fun <T> complete(invoke: Invoke, task: Task<T>) {
    task.addOnCompleteListener { done ->
      failure(done)?.let { return@addOnCompleteListener reject(invoke, it) }
      invoke.resolve()
    }
  }

  /** The task's error as a rejection, or null when it succeeded. */
  private fun failure(task: Task<*>): Rejection? {
    if (task.isSuccessful) return null
    val error = task.exception
    if (error is ApiException && error.statusCode == CommonStatusCodes.SIGN_IN_REQUIRED) {
      return Rejection("NOT_AUTHENTICATED", "Play Games is not signed in")
    }
    val status = (error as? ApiException)?.statusCode?.let { " (status $it)" } ?: ""
    return Rejection("PLAY_GAMES", "${error?.message ?: "Play Games call failed"}$status")
  }

  private fun reject(invoke: Invoke, rejection: Rejection) = invoke.reject(rejection.message, rejection.code)

  private fun <T> parse(invoke: Invoke, cls: Class<T>): T? =
    try {
      invoke.parseArgs(cls)
    } catch (e: Throwable) {
      invoke.reject("Invalid arguments: ${e.message}", "INVALID_ARGUMENT")
      null
    }

  private fun onMain(block: () -> Unit) {
    if (Looper.myLooper() == Looper.getMainLooper()) block() else main.post(block)
  }

  private fun readAppId(): String? =
    try {
      @Suppress("DEPRECATION")
      val raw = applicationInfo().metaData?.get(APP_ID_KEY)?.toString()?.trim()
      // A real project ID is a long number; "0000000000" (or nothing) is the placeholder.
      raw?.takeIf { id -> id.isNotEmpty() && id.all(Char::isDigit) && id.any { it != '0' } }
    } catch (e: Throwable) {
      Log.e(TAG, "Could not read $APP_ID_KEY", e)
      null
    }

  private fun applicationInfo(): ApplicationInfo {
    val pm = activity.packageManager
    return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      pm.getApplicationInfo(activity.packageName, PackageManager.ApplicationInfoFlags.of(PackageManager.GET_META_DATA.toLong()))
    } else {
      @Suppress("DEPRECATION")
      pm.getApplicationInfo(activity.packageName, PackageManager.GET_META_DATA)
    }
  }
}
