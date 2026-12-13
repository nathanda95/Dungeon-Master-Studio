// @vitest-environment jsdom

import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { Campaigns } from '../src/Campaigns'
import { command } from '../src/desktop'

vi.mock('../src/desktop', async (original) => ({
  ...(await original<typeof import('../src/desktop')>()),
  command: vi.fn(),
}))

afterEach(() => {
  cleanup()
  vi.resetAllMocks()
})

test('crée une campagne et garde les actions de session dans son contexte', async () => {
  const campaign = {
    id: 'alpha',
    name: 'Alpha',
    description: '',
    archived: false,
  }
  const draft = {
    id: 'session',
    title: 'Une session',
    description: '',
    status: 'draft',
  }
  let campaigns: (typeof campaign)[] = []
  let status = 'draft'
  vi.mocked(command).mockImplementation(async (name, args) => {
    if (name === 'campaigns') return campaigns
    if (name === 'save_campaign') {
      campaigns = [campaign]
      return campaign.id
    }
    if (name === 'select_campaign') return undefined
    if (name === 'sessions') return [{ ...draft, status }]
    if (name === 'set_session_status') {
      status = (args as { status: string }).status
      return undefined
    }
    throw new Error(name)
  })
  render(<Campaigns />)
  const main = screen.getByRole('region', { name: 'Campagnes' })
  await vi.waitFor(() =>
    expect(
      within(main).getByRole('button', { name: 'Créer' }).closest('fieldset')
        ?.disabled,
    ).toBe(false),
  )
  fireEvent.change(
    within(main).getByRole('textbox', { name: 'Nom de la campagne' }),
    { target: { value: 'Alpha' } },
  )
  fireEvent.click(within(main).getByRole('button', { name: 'Créer' }))
  fireEvent.click(
    await within(main).findByRole('button', { name: 'Sélectionner' }),
  )
  const sessions = await screen.findByRole('region', { name: 'Sessions' })
  fireEvent.click(
    await within(sessions).findByRole('button', { name: 'Marquer prête' }),
  )
  fireEvent.click(
    await within(sessions).findByRole('button', { name: 'Lancer en privé' }),
  )
  expect(await within(sessions).findByText('En cours')).toBeTruthy()
  expect(command).toHaveBeenCalledWith('set_session_status', {
    campaignId: 'alpha',
    id: 'session',
    status: 'running',
    confirmed: false,
  })
})
