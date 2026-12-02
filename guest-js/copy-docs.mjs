// The npm package ships the repository's README and licences, which live one level up.
import { copyFileSync } from 'node:fs'

for (const file of ['README.md', 'LICENSE-MIT', 'LICENSE-APACHE']) {
  copyFileSync(new URL(`../${file}`, import.meta.url), new URL(`./${file}`, import.meta.url))
}
