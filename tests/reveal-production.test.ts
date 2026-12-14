// @vitest-environment jsdom
import { expect, test, vi } from 'vitest'
import {
  moveReveal,
  playRevealSequence,
  revealStyle,
  type PublicReveal,
} from '../src/reveal-layout'
import { RevealPlayer } from '../src/reveal-player'
import { ProjectionSync, type Snapshot } from '../src/projection-sync'
import { keyProblem } from '../src/preferences'

const image = (index: number): PublicReveal => ({
  id: 'public-' + index,
  x: 0.3 + index * 0.02,
  y: 0.52,
  size: 0.3,
  rotation: index,
  depth: index,
  name: null,
  description: null,
  style: 'raw',
})

test('dix images, titres indépendants et noir intégral du calque', () => {
  const host = document.createElement('section')
  const title = document.createElement('div')
  const load = vi.fn(async () => new ArrayBuffer(16))
  const player = new RevealPlayer(host, title, load, () => true)
  const items = Array.from({ length: 10 }, (_, index) => image(index))
  player.render(items, 'Trésor', false)
  expect(host.querySelectorAll('figure')).toHaveLength(10)
  expect(title.textContent).toBe('Trésor')
  player.render(items, null, true)
  expect(host.querySelectorAll('figure')).toHaveLength(10)
  expect(load).toHaveBeenCalledTimes(10)
  expect(title.hidden).toBe(true)
  player.clear()
  expect(host.hidden).toBe(true)
  expect(host.querySelectorAll('figure')).toHaveLength(0)
})

test('un instantané et une resynchronisation ne rejouent pas l’entrée', async () => {
  const state = (revision: number): Snapshot => ({
    streamId: 1,
    revision,
    black: false,
    imageMime: 'image/png',
    imageToken: 'scene',
  })
  const paint = vi.fn()
  const sync = new ProjectionSync(async () => state(2), paint, vi.fn())
  await sync.attach()
  const entrance = { id: 'carte', animation: 'drop' as const }
  await sync.receive({ ...state(3), entrance })
  await sync.receive({ ...state(3), entrance })
  await sync.receive({ ...state(5), entrance, sceneFade: true })
  expect(paint.mock.calls.filter(([frame]) => frame.entrance)).toHaveLength(1)
  expect(paint.mock.lastCall?.[0]).toMatchObject({
    revision: 5,
    entrance: undefined,
    sceneFade: false,
  })
})

test('annuler pendant les 250 ms ne publie aucune entrée en attente', async () => {
  const controller = new AbortController()
  const publish = vi.fn(async () => {})
  const wait = vi.fn(async () => {
    controller.abort()
  })
  await playRevealSequence(10, 250, controller.signal, publish, wait)
  expect(publish.mock.calls).toEqual([[0]])
  expect(wait).toHaveBeenCalledWith(250, controller.signal)
})

test('la largeur est relative au petit côté et le geste reste normalisé', () => {
  const first = image(0)
  const position = moveReveal(first, 'move', 320, -80, {
    width: 1280,
    height: 800,
  })
  expect(position.x).toBe(0.55)
  expect(position.y).toBeCloseTo(0.42)
  expect(
    moveReveal(first, 'resize', 80, 0, { width: 1280, height: 800 }).size,
  ).toBe(0.5)
  expect(revealStyle(first, 3)).toMatchObject({
    left: '30%',
    width: '30cqmin',
    zIndex: 503,
  })
  expect(keyProblem('B', 'B')).toMatch(/même/)
  expect(keyProblem('1', 'B')).toMatch(/soundboard/)
  expect(keyProblem('N', 'M')).toBe('')
})
