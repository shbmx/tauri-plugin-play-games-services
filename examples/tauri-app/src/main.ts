import {
  authenticate,
  showAchievements,
  showLeaderboards,
  submitScore,
  unlockAchievement,
  PlayGamesError
} from 'tauri-plugin-play-games-services-api'

const log = document.querySelector<HTMLPreElement>('#log')!
const value = (id: string) => document.querySelector<HTMLInputElement>(`#${id}`)!.value.trim()

const actions: Record<string, () => Promise<unknown>> = {
  quiet: () => authenticate(),
  signIn: () => authenticate({ interactive: true }),
  score: () => submitScore(value('leaderboard'), 100),
  unlock: () => unlockAchievement(value('achievement')),
  leaderboards: () => showLeaderboards(value('leaderboard') || undefined),
  achievements: () => showAchievements()
}

function write(line: string) {
  log.textContent = `${line}\n${log.textContent ?? ''}`
}

document.addEventListener('click', (event) => {
  const action = (event.target as HTMLElement).dataset.action
  const run = action ? actions[action] : undefined
  if (!run) return
  run().then(
    (result) => write(`${action}: ${JSON.stringify(result ?? 'ok')}`),
    (error) => {
      const e = PlayGamesError.from(error)
      write(`${action}: ${e.code} ${e.message}`)
    }
  )
})

void authenticate().then((state) => write(`launch: ${JSON.stringify(state)}`), () => undefined)
