// @vitest-environment jsdom
import { expect, test } from 'vitest'
import { gridDistance, transform, type Grid } from '../src/map-geometry'
import { matchesSearch } from '../src/library-search'
import {
  defaults,
  preferences,
  savePreferences,
  shortcut,
} from '../src/preferences'
import { nextPlaylistIndex, playlistOrder } from '../src/playlist'

test('la calibration conserve les distances après rotation et zoom', () => {
  const grid: Grid = {
    sizePx: 20,
    meters: 1.5,
    offsetX: 4,
    offsetY: 7,
    showGm: true,
    showPlayer: false,
  }
  const size = { width: 800, height: 600 }
  const converter = transform(
    { centerX: 400, centerY: 300, zoom: 2, rotationDeg: 90 },
    size,
    size,
  )
  const from = converter.toMap(converter.toScreen([0, 0]))
  const to = converter.toMap(converter.toScreen([60, 80]))
  expect(gridDistance(from, to, grid)).toBeCloseTo(7.5)
})

test('la recherche met en correspondance les mots et les étiquettes avec accents', () => {
  expect(matchesSearch('GUE   nuit', ['Carte du Gué', 'Nuit'])).toBe(true)
  expect(matchesSearch('Gué midi', ['Carte du gué', 'nuit'])).toBe(false)
})

test('le raccourci de sécurité fonctionne dans les champs, le son exige le focus hors saisie', () => {
  const input = document.createElement('textarea')
  const outside = document.createElement('button')
  function press(target: HTMLElement, code: string, extra?: KeyboardEventInit) {
    const event = new KeyboardEvent('keydown', { code, altKey: true, ...extra })
    target.dispatchEvent(event)
    return shortcut(event)
  }
  expect(press(input, 'KeyB')).toBe('blackout')
  expect(press(input, 'KeyM')).toBeUndefined()
  expect(press(outside, 'KeyM')).toBe('mute')
  expect(press(outside, 'KeyM', { repeat: true })).toBeUndefined()
  expect(press(outside, 'KeyB', { ctrlKey: true })).toBeUndefined()
})

test('les préférences persistent et la réinitialisation ne touche pas aux autres clés', () => {
  localStorage.clear()
  localStorage.setItem('test-other', 'préservé')
  expect(
    savePreferences({ fogOpacity: 0.8, screen: 'écran', compact: true }),
  ).toBe(true)
  expect(preferences()).toMatchObject({
    fogOpacity: 0.8,
    screen: 'écran',
    compact: true,
  })
  expect(savePreferences(defaults)).toBe(true)
  expect(preferences()).toEqual(defaults)
  expect(localStorage.getItem('test-other')).toBe('préservé')
})

test('les modes de lecture distinguent les boucles et le mélange sans perte de piste', () => {
  expect(playlistOrder(4, 'sequential')).toEqual([0, 1, 2, 3])
  expect(playlistOrder(4, 'shuffle', () => 0)).toEqual([1, 2, 3, 0])
  expect(nextPlaylistIndex(1, 2, 'sequential')).toBeUndefined()
  expect(nextPlaylistIndex(1, 2, 'repeat_all')).toBe(0)
  expect(nextPlaylistIndex(1, 2, 'repeat_one')).toBe(1)
})
