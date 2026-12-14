// @vitest-environment jsdom
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { DndSheet } from '../src/DndSheet'
import { command } from '../src/desktop'
import type { SheetProfile } from '../src/dnd2024'

vi.mock('../src/desktop', () => ({ command: vi.fn(), errorMessage: String }))

afterEach(() => {
  cleanup()
  vi.restoreAllMocks()
  vi.clearAllMocks()
})

test('le grimoire conserve la provenance du sort après confirmation et enregistrement', async () => {
  const confirm = vi
    .spyOn(window, 'confirm')
    .mockReturnValueOnce(false)
    .mockReturnValueOnce(true)
  let stored: SheetProfile['profile'] | null = null
  const sourceEntryId = 'c0b1aa94-cd60-5677-b1ff-d52c203a0a15'
  vi.mocked(command).mockImplementation(async (name, args) => {
    if (name === 'sheet_profile')
      return stored ? { profile: stored, derived: {} } : null
    if (name === 'compendium_search') {
      return [
        {
          id: sourceEntryId,
          name: 'Boule de feu',
          kind: 'spell',
          page: 121,
          pageEnd: 122,
          text: 'Texte officiel',
          level: 3,
          school: 'Évocation',
          castingTime: 'action',
          range: '45 m',
          components: 'V, S, M',
          duration: 'instantanée',
          concentration: false,
          ritual: false,
          spellReading: {
            classes: ['Ensorceleur', 'Magicien'],
            savingThrows: ['Dextérité'],
            effectTypes: ['Dégâts'],
            description: 'Description du sort',
            scaling: 'Les dégâts augmentent de 1d6.',
          },
        },
      ]
    }
    if (name === 'sheet_save_profile') {
      if (!args || !('profile' in args)) throw new Error('Profil absent')
      stored = args.profile as SheetProfile['profile']
      return undefined
    }
    throw new Error(name)
  })
  const sheet = {
    id: 'mira',
    name: 'Mira',
    level: 5,
    hpCurrent: 22,
    hpMax: 22,
    speedM: 9,
    armorClass: 13,
    portraitAssetId: null,
    privateNotes: '',
    traits: '',
    actions: '',
  }
  render(
    <DndSheet
      campaign="c"
      kind="character"
      sheet={sheet}
      list={[sheet]}
      refresh={vi.fn()}
      onProfileRead={vi.fn()}
    />,
  )
  fireEvent.click(screen.getByRole('button', { name: 'Compendium' }))
  const title = await screen.findByText('Boule de feu · p. 121–122')
  fireEvent.click(title)
  const copy = screen.getByRole('button', { name: 'Ajouter au grimoire' })
  fireEvent.click(copy)
  expect(confirm).toHaveBeenCalledWith(expect.stringContaining('Mira'))
  expect(screen.queryByDisplayValue('Boule de feu')).toBeNull()

  fireEvent.click(copy)
  expect(screen.getByDisplayValue('Dextérité')).toBeDefined()
  expect(
    screen.getByDisplayValue('Les dégâts augmentent de 1d6.'),
  ).toBeDefined()
  expect(command).not.toHaveBeenCalledWith(
    'sheet_save_profile',
    expect.anything(),
  )
  fireEvent.click(
    screen.getByRole('button', { name: 'Enregistrer le profil 2024' }),
  )
  await waitFor(() => {
    expect(stored?.spells).toEqual([
      expect.objectContaining({
        name: 'Boule de feu',
        sourceEntryId,
        source: 'SRD 5.2.1 FR · p. 121–122',
      }),
    ])
    expect(stored?.slots).toEqual([])
  })
})

test('la copie d’un objet exige une quantité et laisse les choix d’inventaire au MJ', async () => {
  let stored: SheetProfile['profile'] | null = null
  const sourceEntryId = 'c0b1aa94-cd60-5677-b1ff-d52c203a0a16'
  vi.mocked(command).mockImplementation(async (name, args) => {
    if (name === 'sheet_profile')
      return stored ? { profile: stored, derived: {} } : null
    if (name === 'compendium_search')
      return [
        {
          id: sourceEntryId,
          name: 'Épée longue',
          kind: 'equipment',
          page: 97,
          text: '1d8 tranchants',
          equipmentReading: {
            category: 'Arme',
            price: '15 po',
            weightKg: 1.5,
            mastery: 'Sape',
            damage: '1d8 tranchants',
          },
        },
      ]
    if (name === 'sheet_save_profile') {
      if (!args || !('profile' in args)) throw new Error('Profil absent')
      stored = args.profile as SheetProfile['profile']
      return undefined
    }
    if (name === 'sheet_discoveries') return []
    throw new Error(name)
  })
  const sheet = {
    id: 'mira',
    name: 'Mira',
    level: 5,
    hpCurrent: 22,
    hpMax: 22,
    speedM: 9,
    armorClass: 13,
    portraitAssetId: null,
    privateNotes: '',
    traits: '',
    actions: '',
  }
  render(
    <DndSheet
      campaign="c"
      kind="character"
      sheet={sheet}
      list={[sheet]}
      refresh={vi.fn()}
      onProfileRead={vi.fn()}
    />,
  )
  fireEvent.click(screen.getByRole('button', { name: 'Compendium' }))
  fireEvent.click(await screen.findByText('Épée longue · p. 97'))
  const copy = screen.getByRole('button', { name: 'Ajouter à l’inventaire' })
  fireEvent.click(copy)
  expect(document.activeElement).toBe(screen.getByLabelText('Quantité'))
  expect((screen.getByLabelText('Quantité') as HTMLInputElement).value).toBe('')
  fireEvent.click(screen.getByRole('button', { name: 'Annuler l’ajout' }))
  expect(screen.queryByLabelText('Quantité')).toBeNull()

  fireEvent.click(copy)
  fireEvent.change(screen.getByLabelText('Quantité'), {
    target: { value: '2' },
  })
  fireEvent.click(screen.getByRole('button', { name: 'Confirmer l’ajout' }))
  expect(screen.getByDisplayValue('Sape')).toBeDefined()
  fireEvent.click(
    screen.getByRole('button', { name: 'Enregistrer le profil 2024' }),
  )
  await waitFor(() => {
    expect(stored?.inventory).toEqual([
      expect.objectContaining({
        name: 'Épée longue',
        sourceEntryId,
        quantity: 2,
        price: '15 po',
        weightKg: 1.5,
        mastery: 'Sape',
        equipped: false,
        attuned: false,
      }),
    ])
    expect(stored?.money).toBeUndefined()
  })
})

test('un lien de classe ouvre la fiche exacte et le retour retrouve la recherche', async () => {
  const { Compendium } = await import('../src/Compendium')
  vi.mocked(command).mockImplementation(async (name, args) => {
    if (name !== 'compendium_search' || !args || !('query' in args))
      throw new Error(name)
    const query = args.query as { entry_id?: string }
    if (query.entry_id === 'cercle')
      return [
        {
          id: 'cercle',
          kind: 'subclass',
          name: 'Cercle de la Terre',
          page: 48,
          text: 'Aptitudes',
        },
      ]
    return [
      {
        id: 'druide',
        kind: 'class',
        name: 'Druide',
        page: 43,
        pageEnd: 48,
        navigation: {
          pages: [
            { page: 43, text: 'Aptitudes du druide' },
            { page: 48, text: 'Liste des sorts' },
          ],
          relations: [
            {
              id: 'cercle',
              name: 'Cercle de la Terre',
              label: 'Sous-classe',
              page: 48,
              level: null,
            },
          ],
          unresolved: [{ name: 'Dons', reason: 'non indexée' }],
        },
      },
    ]
  })
  render(<Compendium />)
  fireEvent.change(screen.getByRole('searchbox', { name: 'Rechercher' }), {
    target: { value: 'Druide' },
  })
  expect(await screen.findByText('Druide · p. 43–48')).toBeDefined()
  expect(screen.getByText('Source SRD 5.2.1 FR · p. 48')).toBeDefined()
  const link = screen.getByText('Cercle de la Terre · p. 48')
  fireEvent.click(link)
  const target = await screen.findByText('Cercle de la Terre · p. 48')
  expect(target.closest('details')?.open).toBe(true)
  expect(command).toHaveBeenLastCalledWith('compendium_search', {
    query: expect.objectContaining({ entry_id: 'cercle', search: '' }),
  })
  fireEvent.click(
    screen.getByRole('button', { name: 'Retour à l’entrée précédente' }),
  )
  expect(await screen.findByText('Druide · p. 43–48')).toBeDefined()
  expect(screen.getByRole('searchbox', { name: 'Rechercher' })).toHaveProperty(
    'value',
    'Druide',
  )
})

test('les filtres se combinent et leur remise à zéro relance la recherche complète', async () => {
  const { Compendium } = await import('../src/Compendium')
  vi.mocked(command).mockResolvedValue([])
  render(<Compendium />)
  fireEvent.change(screen.getByLabelText('Catégorie'), {
    target: { value: 'spell' },
  })
  fireEvent.click(screen.getByText('Filtres de la catégorie'))
  fireEvent.change(screen.getByLabelText('Classe'), {
    target: { value: 'rodeur' },
  })
  fireEvent.change(screen.getByLabelText('Concentration'), {
    target: { value: 'yes' },
  })
  fireEvent.change(screen.getByLabelText('Temps d’incantation'), {
    target: { value: 'Réaction' },
  })
  await waitFor(() => {
    expect(command).toHaveBeenLastCalledWith('compendium_search', {
      query: expect.objectContaining({
        kind: 'spell',
        facets: [
          { key: 'classes', value: 'rodeur' },
          { key: 'concentration', value: 'yes' },
          { key: 'castingTime', value: 'reaction' },
        ],
      }),
    })
  })
  fireEvent.click(
    screen.getByRole('button', { name: 'Réinitialiser les filtres' }),
  )
  expect(screen.queryByLabelText('Concentration')).toBeNull()
  expect(command).toHaveBeenLastCalledWith('compendium_search', {
    query: expect.objectContaining({ kind: null, facets: [], offset: 0 }),
  })
})
