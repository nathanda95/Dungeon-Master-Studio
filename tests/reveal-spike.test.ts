import { expect, test } from 'vitest'
import { RevealState } from '../spikes/lab/reveal-state'

test('un événement rejoué ne modifie pas un instantané restauré', () => {
  const state = new RevealState()
  const items = [{ id: 1, x: 0.5, y: 0.5, width: 0.2, rotation: 12 }]
  expect(state.apply(42, items)).toBe(true)
  state.snapshot([])
  expect(state.apply(42, items)).toBe(false)
  expect(state.items).toEqual([])
})
