// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react'
import { afterEach, expect, test } from 'vitest'
import { SheetSummary } from '../src/SheetReader'

afterEach(cleanup)

test('les notes privées gardent leurs lignes et les antislashs hors du volet SRD', () => {
  const personal = 'Plan A\\nPlan B\nDeuxième ligne'
  render(
    <SheetSummary
      sheet={{
        armorClass: 17,
        hpCurrent: 21,
        hpMax: 21,
        speedM: 9,
        privateNotes: personal,
        srdSource: { page: 316, text: 'Fée\nCA 17\nActions' },
      }}
    />,
  )
  const source = screen.getByText('Source SRD 5.2.1 FR · p. 316')
  const details = source.closest('details')!
  const notes = screen.getByText('Notes privées').parentElement!
  expect(details.open).toBe(false)
  expect(within(details).queryByText('Notes privées')).toBeNull()
  expect(notes.querySelector('p')?.textContent).toBe(personal)
  expect(screen.getAllByText('CA', { exact: true })).toHaveLength(1)
})

test('une fiche personnelle affiche ses notes seules', () => {
  render(<SheetSummary sheet={{ privateNotes: 'Note de rencontre' }} />)
  expect(screen.getByText('Note de rencontre')).toBeDefined()
  expect(screen.queryByText(/Source SRD/)).toBeNull()
})

test('le lecteur distingue les valeurs du combat, les caractéristiques et les actions', () => {
  render(
    <SheetSummary
      sheet={{
        armorClass: 17,
        hpCurrent: 4,
        hpMax: 21,
        speedM: 9,
      }}
      live={{ initiative: 12, temporaryHp: 3 }}
      reading={{
        derived: { modifiers: { dexterity: 2 }, proficiency: 2, initiative: 2 },
        profile: {
          abilities: { dexterity: 15 },
          skills: {},
          saves: {
            dexterity: { explicitBonus: 4, adjustment: null, training: null },
          },
          movementM: {},
          proficiencies: [],
          features: [
            {
              name: 'Cimeterre',
              description: 'Corps à corps',
              category: 'action',
              resource: null,
            },
            {
              name: 'Fuite agile',
              description: 'Désengagement',
              category: 'bonus',
              resource: null,
            },
          ],
          resources: [],
          attacks: [],
          casting: [],
          resistances: [],
          vulnerabilities: [],
          immunities: [],
          conditionImmunities: [],
          senses: [],
          languages: [],
          initiativeOverride: 2,
          proficiencyOverride: 2,
          armorMethod: null,
        },
      }}
    />,
  )
  expect(screen.getByText('4 / 21 (+3 temp.)')).toBeDefined()
  expect(
    screen.getByText('Initiative du combat').nextElementSibling?.textContent,
  ).toBe('12')
  expect(
    screen.getByText('Initiative de référence').nextElementSibling?.textContent,
  ).toBe('+2')
  const row = screen.getByRole('row', { name: /Dextérité/ })
  expect(
    within(row)
      .getAllByRole('cell')
      .map((cell) => cell.textContent),
  ).toEqual(['15', '+2', '+4'])
  const actions = screen.getByText('Actions').closest('details')!
  expect(actions.open).toBe(true)
  expect(within(actions).getByText('Cimeterre')).toBeDefined()
  expect(within(actions).queryByText('Fuite agile')).toBeNull()
})
