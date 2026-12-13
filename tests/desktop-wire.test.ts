import { expect, test } from 'vitest'
import wire from './fixtures/desktop-wire.json'
import {
  errorMessage,
  type DesktopError,
  type PlayerState,
} from '../src/desktop'

test('consomme les exemples binaires JSON vérifiés côté Rust', () => {
  const player: PlayerState = wire.player
  const error: DesktopError = wire.error
  expect(player).toEqual({ black: true })
  expect(errorMessage(error)).toBe('Entrée invalide.')
})
