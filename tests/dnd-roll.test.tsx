// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { DndRoll } from '../src/DndRoll'
import { command } from '../src/desktop'
import type { Dnd2024Profile } from '../src/dnd2024'

vi.mock('../src/desktop', () => ({ command: vi.fn(), errorMessage: String }))
afterEach(cleanup)

test('un résultat physique est envoyé au moteur privé pour chaque participant sélectionné', async () => {
  vi.mocked(command).mockResolvedValue({
    abilityModifier: 3,
    trainingBonus: 0,
    adjustment: 0,
    exhaustionPenalty: 0,
    total: 3,
    threshold: 7,
    probability: 0.7,
    finalResult: 10,
    success: true,
  })
  const profile = { abilities: { strength: 17 } } as Dnd2024Profile
  render(
    <DndRoll
      entries={[
        { id: 'hero', name: 'Alix', level: 1, profile },
        { id: 'ally', name: 'Eden', level: 1, profile },
      ]}
    />,
  )
  fireEvent.click(screen.getByText('Assistant de jets physiques'))
  fireEvent.click(screen.getByLabelText('Eden'))
  const dice = screen.getAllByLabelText('d20 physique')
  fireEvent.change(dice[0], { target: { value: '7' } })
  fireEvent.click(screen.getByRole('button', { name: 'Calculer le seuil' }))
  expect(await screen.findByText('Alix · 7+')).toBeTruthy()
  expect(await screen.findByText('Eden · 7+')).toBeTruthy()
  expect(command).toHaveBeenNthCalledWith(
    1,
    'dnd_check',
    expect.objectContaining({
      request: expect.objectContaining({ physicalRoll: 7 }),
    }),
  )
  expect(command).toHaveBeenNthCalledWith(
    2,
    'dnd_check',
    expect.objectContaining({
      request: expect.objectContaining({ physicalRoll: null }),
    }),
  )
})
