/**
 * Google Play Games Services (v2) for Tauri apps: sign-in, leaderboard scores, achievements and
 * the Play Games leaderboard and achievement screens.
 *
 * Play Games only exists on Android. On every other platform each function rejects with a
 * {@link PlayGamesError} whose `code` is `"UNSUPPORTED"`.
 *
 * @module
 */

import { invoke } from '@tauri-apps/api/core'

/** The player's Play Games sign-in state. */
export interface AuthState {
  /** `true` when the player is signed in to Play Games. */
  authenticated: boolean
  /**
   * `false` when the app has no Play Games project ID in its manifest (or still has the
   * `0000000000` placeholder). The plugin then never touches the Play Games SDK.
   */
  configured: boolean
}

/** Options for {@link authenticate}. */
export interface AuthenticateOptions {
  /**
   * When `true`, the Play Games sign-in screen may be shown and the promise settles once the
   * player finishes with it. When `false` (the default), no UI is shown.
   */
  interactive?: boolean
}

/** Options for {@link submitScore}. */
export interface SubmitScoreOptions {
  /** A tag stored with the score: URL-safe characters (`[A-Za-z0-9._~-]`), at most 64. */
  scoreTag?: string
}

/** The answer of the achievement functions. */
export interface AchievementState {
  /** `true` when the achievement is now unlocked. */
  unlocked: boolean
}

/** The answer of the functions that open a Play Games screen, once the player closes it. */
export interface ScreenClosed {
  /** `true` when the player signed out of Play Games from inside the screen. */
  signedOut: boolean
}

/**
 * Why a call failed:
 *
 * - `UNSUPPORTED`: not running on Android.
 * - `NOT_CONFIGURED`: the app has no Play Games project ID (see the README).
 * - `NOT_AUTHENTICATED`: the player is not signed in to Play Games.
 * - `NO_ACTIVITY`: a Play Games screen could not be started.
 * - `PLAY_GAMES`: the Play Games SDK returned an error (unknown ID, network, ...); see `message`.
 * - `INVALID_ARGUMENT`: an argument was rejected before reaching Play Games.
 * - `UNKNOWN`: anything else, e.g. the command is not allowed by the app's capabilities.
 */
export type PlayGamesErrorCode =
  | 'UNSUPPORTED'
  | 'NOT_CONFIGURED'
  | 'NOT_AUTHENTICATED'
  | 'NO_ACTIVITY'
  | 'PLAY_GAMES'
  | 'INVALID_ARGUMENT'
  | 'UNKNOWN'

const KNOWN_CODES: readonly PlayGamesErrorCode[] = [
  'UNSUPPORTED',
  'NOT_CONFIGURED',
  'NOT_AUTHENTICATED',
  'NO_ACTIVITY',
  'PLAY_GAMES',
  'INVALID_ARGUMENT'
]

/** The error every function in this module rejects with. */
export class PlayGamesError extends Error {
  /** Machine-readable reason; see {@link PlayGamesErrorCode}. */
  readonly code: PlayGamesErrorCode

  constructor(code: PlayGamesErrorCode, message: string) {
    super(message)
    this.name = 'PlayGamesError'
    this.code = code
  }

  /** Normalizes whatever `invoke` rejected with (an object from Kotlin or Rust, or a string). */
  static from(error: unknown): PlayGamesError {
    if (error instanceof PlayGamesError) return error
    if (typeof error === 'object' && error !== null) {
      const { code, message } = error as { code?: unknown; message?: unknown }
      const known = KNOWN_CODES.find((value) => value === code)
      const text = typeof message === 'string' ? message : String(code ?? 'Play Games call failed')
      return new PlayGamesError(known ?? 'UNKNOWN', text)
    }
    const text = typeof error === 'string' ? error : 'Play Games call failed'
    return new PlayGamesError('UNKNOWN', text)
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(`plugin:play-games-services|${command}`, args)
  } catch (error) {
    throw PlayGamesError.from(error)
  }
}

function invalid(message: string): PlayGamesError {
  return new PlayGamesError('INVALID_ARGUMENT', message)
}

function requireId(name: string, id: string): void {
  if (!id) throw invalid(`${name} must not be empty`)
}

/**
 * Signs the player in to Play Games.
 *
 * Play Games signs returning players in by itself when the app starts. Call `authenticate()`
 * (quiet) at launch to learn the result; it never shows UI. Call it with `interactive: true`
 * when the player asks for Play Games (e.g. taps a leaderboard button) to show the sign-in screen.
 *
 * Declining never rejects; it resolves `{ authenticated: false }`. Without a project ID it
 * resolves `{ authenticated: false, configured: false }`.
 *
 * @example
 * ```ts
 * import { authenticate } from 'tauri-plugin-play-games-services-api'
 * const { authenticated } = await authenticate()
 * ```
 */
export async function authenticate(options: AuthenticateOptions = {}): Promise<AuthState> {
  return await call<AuthState>('authenticate', { interactive: options.interactive ?? false })
}

/** The player's sign-in state, without starting a sign-in. */
export async function isAuthenticated(): Promise<AuthState> {
  return await call<AuthState>('is_authenticated')
}

/**
 * Submits a score to a leaderboard. Rejects with `NOT_AUTHENTICATED` when signed out and with
 * `PLAY_GAMES` when, for example, the leaderboard ID does not exist.
 *
 * @param leaderboardId The leaderboard ID generated by Play Console (`CgkI…`).
 * @param score An integer score (for time leaderboards: milliseconds).
 *
 * @example
 * ```ts
 * await submitScore('CgkIxxxxxxxxxxEAIQAQ', 1200)
 * ```
 */
export async function submitScore(
  leaderboardId: string,
  score: number,
  options: SubmitScoreOptions = {}
): Promise<void> {
  requireId('leaderboardId', leaderboardId)
  if (!Number.isSafeInteger(score)) throw invalid('score must be an integer')
  const { scoreTag } = options
  await call<unknown>('submit_score', { leaderboardId, score, ...(scoreTag ? { scoreTag } : {}) })
}

/** Unlocks a standard achievement. */
export async function unlockAchievement(achievementId: string): Promise<AchievementState> {
  requireId('achievementId', achievementId)
  return await call<AchievementState>('unlock_achievement', { achievementId })
}

/**
 * Game Center–style progress, for code shared with iOS: `100` (the default) unlocks the
 * achievement; anything less resolves `{ unlocked: false }` without doing anything. Use
 * {@link incrementAchievement} for incremental achievements.
 */
export async function reportAchievement(achievementId: string, percent = 100): Promise<AchievementState> {
  requireId('achievementId', achievementId)
  if (!Number.isFinite(percent)) throw invalid('percent must be a finite number')
  return await call<AchievementState>('report_achievement', { achievementId, percent })
}

/** Adds `steps` (default 1) to an incremental achievement. Resolves whether it is now unlocked. */
export async function incrementAchievement(achievementId: string, steps = 1): Promise<AchievementState> {
  requireId('achievementId', achievementId)
  if (!Number.isInteger(steps) || steps < 1) throw invalid('steps must be a positive integer')
  return await call<AchievementState>('increment_achievement', { achievementId, steps })
}

/**
 * Opens one leaderboard, or all leaderboards when `leaderboardId` is omitted. Resolves when the
 * player closes the screen. Rejects with `NOT_AUTHENTICATED` when signed out.
 */
export async function showLeaderboards(leaderboardId?: string): Promise<ScreenClosed> {
  return await call<ScreenClosed>('show_leaderboards', leaderboardId ? { leaderboardId } : {})
}

/** Opens the achievements. Resolves when the player closes the screen. */
export async function showAchievements(): Promise<ScreenClosed> {
  return await call<ScreenClosed>('show_achievements')
}

/** Opens all leaderboards: the closest Play Games has to Game Center's dashboard. */
export async function showDashboard(): Promise<ScreenClosed> {
  return await call<ScreenClosed>('show_dashboard')
}
