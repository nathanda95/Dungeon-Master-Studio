import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { SheetProfile } from './dnd2024'
import { SheetSummary } from './SheetReader'

export type Entry = {
  id: string
  name: string
  kind: string
  page: number
  pageEnd?: number | null
  totalCount?: number
  creatureReading?:
    | (SheetProfile & {
        armorClass: number | null
        hpMax: number | null
        speedM: number | null
        review: string[]
      })
    | null
  equipmentReading?: {
    category: string
    price: string | null
    weightKg: number | null
    rarity: string | null
    properties: string | null
    mastery: string | null
    attunement: string | null
    damage: string | null
    armorClass: string | null
  } | null
  spellReading?: {
    classes: string[]
    savingThrows: string[]
    effectTypes: string[]
    description: string
    scaling: string | null
  } | null
  navigation?: {
    pages: { page: number; text: string }[] | null
    relations:
      | {
          id: string
          name: string
          label: string
          page: number
          level: number | null
        }[]
      | null
    unresolved: { name: string; reason: string }[] | null
  } | null
  text: string
  classification: string | null
  challenge: string | null
  level: number | null
  school: string | null
  castingTime: string | null
  range: string | null
  components: string | null
  duration: string | null
  concentration: boolean | null
  ritual: boolean | null
}
const kinds = {
  creature: 'Créatures',
  spell: 'Sorts',
  equipment: 'Équipement',
  magicItem: 'Objets magiques',
  condition: 'États',
  rule: 'Règles',
  class: 'Classes',
  subclass: 'Sous-classes',
  species: 'Espèces',
  background: 'Historiques',
  feat: 'Dons',
}

const fold = (text: string) =>
  text
    .toLowerCase()
    .replaceAll('œ', 'oe')
    .replaceAll('æ', 'ae')
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '')

const yesNo = [
  ['yes', 'Oui'],
  ['no', 'Non'],
  ['unknown', 'Non renseigné'],
] as const
const choices = (values: string[]) =>
  values.map((value) => [fold(value), value] as const)
type Facet = {
  key: string
  label: string
  options?: readonly (readonly [string, string])[]
  score?: boolean
}

const creatureFacets: Facet[] = [
  { key: 'creatureType', label: 'Type de créature' },
  {
    key: 'size',
    label: 'Taille',
    options: choices(['TP', 'P', 'M', 'G', 'TG', 'Gig']),
  },
  { key: 'alignment', label: 'Alignement' },
  {
    key: 'movement',
    label: 'Déplacement',
    options: choices(['Marche', 'Vol', 'Nage', 'Escalade', 'Fouissement']),
  },
  { key: 'defense', label: 'Défense' },
  { key: 'trait', label: 'Trait' },
  { key: 'tags', label: 'Sous-type' },
  ...[
    ['strength', 'Force'],
    ['dexterity', 'Dextérité'],
    ['constitution', 'Constitution'],
    ['intelligence', 'Intelligence'],
    ['wisdom', 'Sagesse'],
    ['charisma', 'Charisme'],
  ].map(([key, label]) => ({ key, label, score: true })),
]

const spellFacets: Facet[] = [
  {
    key: 'classes',
    label: 'Classe',
    options: choices([
      'Barde',
      'Clerc',
      'Druide',
      'Ensorceleur',
      'Magicien',
      'Occultiste',
      'Paladin',
      'Rôdeur',
    ]),
  },
  {
    key: 'school',
    label: 'École',
    options: choices([
      'Abjuration',
      'Divination',
      'Enchantement',
      'Évocation',
      'Illusion',
      'Invocation',
      'Nécromancie',
      'Transmutation',
    ]),
  },
  { key: 'concentration', label: 'Concentration', options: yesNo },
  { key: 'ritual', label: 'Rituel', options: yesNo },
  { key: 'castingTime', label: 'Temps d’incantation' },
  {
    key: 'effect',
    label: 'Effet repéré',
    options: choices(['Dégâts', 'Soins', 'Attaque de sort', 'État']),
  },
]

const equipmentFacets: Facet[] = [
  { key: 'category', label: 'Type d’objet' },
  { key: 'price', label: 'Prix exact' },
  {
    key: 'rarity',
    label: 'Rareté',
    options: choices([
      'Courant',
      'Peu courant',
      'Rare',
      'Très rare',
      'Légendaire',
      'Artefact',
      'Rareté variable',
    ]),
  },
  { key: 'properties', label: 'Propriété' },
  { key: 'mastery', label: 'Maîtrise' },
  { key: 'attunement', label: 'Harmonisation requise', options: yesNo },
]

export function sourcePages(entry: Pick<Entry, 'page' | 'pageEnd'>) {
  return entry.pageEnd && entry.pageEnd > entry.page
    ? 'p. ' + entry.page + '–' + entry.pageEnd
    : 'p. ' + entry.page
}

function SpellReading({ entry }: { entry: Entry }) {
  const reading = entry.spellReading
  if (!reading) return <p className="dnd-reference-text">{entry.text}</p>
  const fields = [
    ['École', entry.school],
    ['Niveau', entry.level === 0 ? 'Tour de magie' : entry.level],
    ['Classes', reading.classes.join(', ')],
    ['Temps d’incantation', entry.castingTime],
    ['Portée', entry.range],
    ['Composantes', entry.components],
    ['Durée', entry.duration],
    [
      'Concentration',
      entry.concentration === true
        ? 'Oui'
        : entry.concentration === false
          ? 'Non'
          : null,
    ],
    [
      'Rituel',
      entry.ritual === true ? 'Oui' : entry.ritual === false ? 'Non' : null,
    ],
    ['Sauvegardes mentionnées', reading.savingThrows.join(', ')],
    ['Effets repérés', reading.effectTypes.join(', ')],
  ]
  return (
    <div className="sheet-reader">
      <dl className="creature-details">
        {fields.map(
          ([label, value]) =>
            value != null &&
            value !== '' && (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{value}</dd>
              </div>
            ),
        )}
      </dl>
      <p className="dnd-reference-text">{reading.description}</p>
      <details className="sheet-reading-block">
        <summary>Source SRD 5.2.1 FR · {sourcePages(entry)}</summary>
        <p>{entry.text}</p>
      </details>
    </div>
  )
}

function EquipmentReading({ entry }: { entry: Entry }) {
  const reading = entry.equipmentReading!
  const fields = [
    ['Catégorie', reading.category],
    ['Prix', reading.price],
    [
      'Poids',
      reading.weightKg == null
        ? null
        : reading.weightKg.toLocaleString('fr-FR') + ' kg',
    ],
    ['Rareté', reading.rarity],
    ['Propriétés', reading.properties],
    ['Maîtrise', reading.mastery],
    ['Harmonisation', reading.attunement],
    ['Dégâts', reading.damage],
    ['CA', reading.armorClass],
  ]
  return (
    <div className="sheet-reader">
      <dl className="creature-details">
        {fields.map(([label, value]) => (
          <div key={label}>
            <dt>{label}</dt>
            <dd>{value ?? 'Non renseigné'}</dd>
          </div>
        ))}
      </dl>
      <details className="sheet-reading-block">
        <summary>Source SRD 5.2.1 FR · {sourcePages(entry)}</summary>
        <p>{entry.text}</p>
      </details>
    </div>
  )
}

function RelatedOptions({
  entry,
  openEntry,
}: {
  entry: Entry
  openEntry: (id: string) => void
}) {
  const links = entry.navigation?.relations ?? []
  const groups = new Map<string, typeof links>()
  for (const link of links) {
    const group = groups.get(link.label) ?? []
    group.push(link)
    groups.set(link.label, group)
  }
  return (
    <>
      {[...groups].map(([label, group]) => (
        <details className="sheet-reading-block" key={label}>
          <summary>
            {label} ({group.length})
          </summary>
          <ul className="compendium-links">
            {group.map((linked) => (
              <li key={linked.id}>
                <button type="button" onClick={() => openEntry(linked.id)}>
                  {linked.name} · p. {linked.page}
                  {linked.level != null &&
                    (linked.level === 0
                      ? ' · Tour de magie'
                      : ' · Niveau ' + linked.level)}
                </button>
              </li>
            ))}
          </ul>
        </details>
      ))}
      {!!entry.navigation?.unresolved?.length && (
        <details className="sheet-reading-block">
          <summary>Références à vérifier</summary>
          <ul>
            {entry.navigation.unresolved.map(({ name, reason }) => (
              <li key={name}>
                {name} · {reason}
              </li>
            ))}
          </ul>
        </details>
      )}
    </>
  )
}

export function Compendium({
  onCopy,
  copyKind,
}: {
  onCopy?: (entry: Entry) => void
  copyKind?: keyof typeof kinds
}) {
  const [query, setQuery] = useState('')
  const [kind, setKind] = useState('')
  const [challenge, setChallenge] = useState('')
  const [level, setLevel] = useState('')
  const [detail, setDetail] = useState('')
  const [facets, setFacets] = useState<Record<string, string>>({})
  const [offset, setOffset] = useState(0)
  const [entries, setEntries] = useState<Entry[]>([])
  const [error, setError] = useState('')
  const [trail, setTrail] = useState<{ from: string; to: string }[]>([])
  const [reopened, setReopened] = useState('')
  const linkedId = trail.at(-1)?.to

  const availableFacets =
    kind === 'creature'
      ? creatureFacets
      : kind === 'spell'
        ? spellFacets
        : kind === 'equipment' || kind === 'magicItem'
          ? equipmentFacets
          : []
  const count = entries[0]?.totalCount ?? entries.length
  useEffect(() => {
    let current = true
    void command<Entry[]>('compendium_search', {
      query: linkedId
        ? {
            search: '',
            detail: '',
            kind: null,
            challenge: null,
            level: null,
            offset: 0,
            entry_id: linkedId,
          }
        : {
            search: fold(query),
            detail: fold(detail),
            facets: Object.entries(facets)
              .map(([key, value]) => ({ key, value: fold(value) }))
              .filter(({ value }) => value !== ''),
            kind: kind || null,
            challenge: kind === 'creature' ? challenge || null : null,
            level: kind === 'spell' && level !== '' ? Number(level) : null,
            offset,
          },
    })
      .then((items) => {
        if (current) {
          setEntries(items)
          setError('')
        }
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [query, detail, kind, challenge, level, offset, linkedId, facets])
  return (
    <section className="card studio-card">
      <h2>Compendium français</h2>
      <p>
        Cette œuvre inclut du matériel issu du System Reference Document 5.2.1
        (« SRD 5.2.1 ») de Wizards of the Coast LLC, disponible à l’adresse
        https://www.dndbeyond.com/srd. Le SRD 5.2.1 est régi par la Licence
        Creative Commons Attribution 4.0 International, disponible à l’adresse
        https://creativecommons.org/licenses/by/4.0/legalcode.
      </p>
      <p>Source française. Mise en forme extraite du PDF.</p>
      {linkedId ? (
        <button
          type="button"
          onClick={() => {
            setReopened(trail.at(-1)?.from ?? '')
            setEntries([])
            setTrail(trail.slice(0, -1))
          }}
        >
          Retour à l’entrée précédente
        </button>
      ) : (
        <div className="combat-actions">
          <label>
            Rechercher{' '}
            <input
              type="search"
              maxLength={120}
              value={query}
              onChange={(event) => {
                setQuery(event.target.value)
                setOffset(0)
              }}
            />
          </label>
          <label>
            Catégorie{' '}
            <select
              value={kind}
              onChange={(event) => {
                setKind(event.target.value)
                setOffset(0)
                setFacets({})
                setChallenge('')
                setLevel('')
              }}
            >
              <option value="">Toutes</option>
              {Object.entries(kinds).map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          <label>
            Texte du profil{' '}
            <input
              type="search"
              maxLength={120}
              value={detail}
              onChange={(event) => {
                setDetail(event.target.value)
                setOffset(0)
              }}
            />
          </label>
          {kind === 'creature' && (
            <label>
              FP{' '}
              <input
                value={challenge}
                onChange={(event) => {
                  setChallenge(event.target.value)
                  setOffset(0)
                }}
              />
            </label>
          )}
          {kind === 'spell' && (
            <label>
              Niveau{' '}
              <select
                value={level}
                onChange={(event) => {
                  setLevel(event.target.value)
                  setOffset(0)
                }}
              >
                <option value="">Tous</option>
                {Array.from({ length: 10 }, (_, index) => (
                  <option key={index}>{index}</option>
                ))}
              </select>
            </label>
          )}
        </div>
      )}
      {!linkedId && availableFacets.length > 0 && (
        <details className="sheet-reading-block">
          <summary>Filtres de la catégorie</summary>
          <div className="combat-actions">
            {availableFacets.map(({ key, label, options, score }) => {
              const setValue = (value: string) => {
                setFacets((values) => ({ ...values, [key]: value }))
                setOffset(0)
              }
              return (
                <label key={key}>
                  {label}{' '}
                  {options ? (
                    <select
                      value={facets[key] ?? ''}
                      onChange={(event) => setValue(event.target.value)}
                    >
                      <option value="">Tous</option>
                      {options.map(([value, name]) => (
                        <option key={value} value={value}>
                          {name}
                        </option>
                      ))}
                    </select>
                  ) : (
                    <input
                      type={score ? 'number' : 'search'}
                      min={score ? 1 : undefined}
                      max={score ? 30 : undefined}
                      maxLength={120}
                      value={facets[key] ?? ''}
                      onChange={(event) => setValue(event.target.value)}
                    />
                  )}
                </label>
              )
            })}
          </div>
        </details>
      )}
      {!linkedId && (
        <div className="combat-actions">
          <button
            type="button"
            onClick={() => {
              setQuery('')
              setDetail('')
              setKind('')
              setChallenge('')
              setLevel('')
              setFacets({})
              setOffset(0)
              setReopened('')
            }}
          >
            Réinitialiser les filtres
          </button>
          <output>
            {count === 0
              ? 'Aucun résultat'
              : count + (count === 1 ? ' résultat' : ' résultats')}
          </output>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      <ul className="studio-list">
        {entries.map((entry) => (
          <li key={entry.id}>
            <details
              open={entry.id === linkedId || entry.id === reopened || undefined}
            >
              <summary>
                {entry.name} · {sourcePages(entry)}
                {!entry.creatureReading && entry.challenge
                  ? ' · FP ' + entry.challenge
                  : ''}
              </summary>
              {entry.creatureReading ? (
                <SheetSummary
                  reading={entry.creatureReading}
                  sheet={{
                    armorClass: entry.creatureReading.armorClass,
                    hpMax: entry.creatureReading.hpMax,
                    speedM: entry.creatureReading.speedM,
                    srdSource: {
                      page: entry.page,
                      pageEnd: entry.pageEnd ?? undefined,
                      text: entry.text,
                      statBlockReview: entry.creatureReading.review,
                    },
                  }}
                />
              ) : entry.kind === 'spell' ? (
                <SpellReading entry={entry} />
              ) : entry.equipmentReading ? (
                <EquipmentReading entry={entry} />
              ) : entry.navigation?.pages?.length ? (
                <div className="sheet-reader">
                  {entry.navigation.pages.map(({ page, text }, index) => (
                    <details
                      className="sheet-reading-block"
                      key={page}
                      open={index === 0 || undefined}
                    >
                      <summary>Source SRD 5.2.1 FR · p. {page}</summary>
                      <p>{text}</p>
                    </details>
                  ))}
                </div>
              ) : (
                <p className="dnd-reference-text">{entry.text}</p>
              )}
              <RelatedOptions
                entry={entry}
                openEntry={(id) => {
                  setEntries([])
                  setTrail([...trail, { from: entry.id, to: id }])
                }}
              />
              {onCopy &&
                (!copyKind || copyKind === entry.kind) &&
                (!['equipment', 'magicItem'].includes(entry.kind) ||
                  entry.equipmentReading) && (
                  <button type="button" onClick={() => onCopy(entry)}>
                    {entry.kind === 'spell'
                      ? 'Ajouter au grimoire'
                      : entry.equipmentReading
                        ? 'Ajouter à l’inventaire'
                        : 'Copier sur le brouillon de fiche'}
                  </button>
                )}
            </details>
          </li>
        ))}
      </ul>
      {!linkedId && (
        <div className="combat-actions">
          <button
            disabled={offset === 0}
            onClick={() => setOffset(offset - 30)}
          >
            Précédent
          </button>
          <button
            disabled={offset + entries.length >= count}
            onClick={() => setOffset(offset + 30)}
          >
            Suivant
          </button>
        </div>
      )}
    </section>
  )
}
