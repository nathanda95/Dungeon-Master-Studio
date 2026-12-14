// @vitest-environment jsdom
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { Combat } from '../src/Combat'
import { command } from '../src/desktop'
import { GmAudio } from '../src/gm-audio'

vi.mock('../src/desktop', () => ({ command: vi.fn(), errorMessage: String }))
afterEach(() => {
  cleanup()
  vi.clearAllMocks()
})

test('le glisser-déposer change l’ordre sans déplacer le marqueur du tour actif', async () => {
  const participant = (id: string, name: string) => ({
    id,
    name,
    initiative: null,
    hpCurrent: null,
    hpMax: null,
    hpTemp: 0,
    canUndoHealth: false,
    characterId: null,
    isPublic: false,
    sheetSnapshotJson: {},
    conditions: [],
    concentration: null,
  })
  const a = participant('a', 'Alix')
  const b = participant('b', 'Bastien')
  const fight = {
    id: 'combat',
    name: 'Veille',
    status: 'running',
    activeParticipantId: 'a',
    roundNumber: 1,
    campaignId: 'campagne',
    participants: [a, b],
    concentrationReminder: null,
  }
  vi.mocked(command).mockImplementation(async (name) => {
    switch (name) {
      case 'combat_list':
        return [fight]
      case 'combat_action':
        return { ...fight, participants: [b, a] }
      case 'gm_projection':
        return { campaign: null }
      default:
        return []
    }
  })
  render(<Combat audio={new GmAudio()} />)
  const handle = await screen.findByRole('button', { name: 'Glisser Alix' })
  const target = screen
    .getByRole('button', { name: 'Glisser Bastien' })
    .closest('li')
  expect(target).toBeTruthy()
  const dataTransfer = { setData: vi.fn(), effectAllowed: 'none' }
  fireEvent.dragStart(handle, { dataTransfer })
  fireEvent.drop(target!, { dataTransfer })
  await waitFor(() =>
    expect(command).toHaveBeenCalledWith('combat_action', {
      id: 'combat',
      action: { kind: 'reorder', ids: ['b', 'a'] },
    }),
  )
  const rows = within(
    screen.getByRole('list', { name: 'Ordre des participants' }),
  ).getAllByRole('listitem')
  expect(rows[0].textContent).toContain('Bastien')
  expect(rows[1].getAttribute('aria-current')).toBe('step')
})
