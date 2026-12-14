import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'

const styles = readFileSync('src/styles.css', 'utf8')

function luminance(hex: string) {
  const values = [0, 2, 4].map((index) => {
    const channel = parseInt(hex.slice(index, index + 2), 16) / 255
    return channel <= 0.04045
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * values[0] + 0.7152 * values[1] + 0.0722 * values[2]
}

function color(token: string) {
  const match = new RegExp('--' + token + ': #([a-f0-9]{6})').exec(styles)
  if (!match) throw Error('Couleur Obsidian non trouvée.')
  return luminance(match[1])
}

test('textes et états Obsidian conservent le contraste sur les surfaces sombres', () => {
  for (const text of [
    'text-primary',
    'text-secondary',
    'accent',
    'success',
    'warning',
    'danger',
  ]) {
    for (const surface of ['background', 'sidebar', 'panel', 'surface']) {
      expect(
        (color(text) + 0.05) / (color(surface) + 0.05),
        text + ' sur ' + surface,
      ).toBeGreaterThanOrEqual(4.5)
    }
  }
})
