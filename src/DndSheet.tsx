import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import {
  abilityLabels,
  skillLabels,
  type Ability,
  type Dnd2024Profile,
  type SheetProfile,
  type Skill,
} from './dnd2024'
import { DndRoll } from './DndRoll'
import type { Sheet, SheetKind } from './Sheets'
import { Compendium } from './Compendium'

type Row = Record<string, string | number | boolean | null | undefined>
type Field = {
  key: string
  label: string
  kind?: 'number' | 'bool' | 'area'
  choices?: [string, string][]
}
const field = (key: string, label: string, kind?: Field['kind']): Field => ({
  key,
  label,
  kind,
})
const textFields = (pairs: [string, string][]) =>
  pairs.map(([key, label]) => field(key, label))
const identityFields = textFields([
  ['player', 'Joueur'],
  ['species', 'Espèce'],
  ['heritage', 'Héritage'],
  ['background', 'Historique'],
  ['alignment', 'Alignement'],
  ['size', 'Taille'],
  ['age', 'Âge'],
])
const creatureFields = textFields([
  ['category', 'Type et sous-type'],
  ['challenge', 'Facteur de puissance'],
  ['hpFormula', 'Formule des PV'],
])
const detailFields = [
  ['appearance', 'Apparence'],
  ['personality', 'Personnalité'],
  ['motivations', 'Motivations'],
  ['relations', 'Relations'],
  ['story', 'Histoire'],
] as const
const checks = [
  ['none', 'Aucune'],
  ['half', 'Partielle'],
  ['proficient', 'Maîtrise'],
  ['expertise', 'Expertise'],
] as [string, string][]
const abilities = Object.entries(abilityLabels) as [Ability, string][]
const listNames = [
  ['proficiencies', 'Maîtrises'],
  ['resistances', 'Résistances'],
  ['vulnerabilities', 'Vulnérabilités'],
  ['immunities', 'Immunités aux dégâts'],
  ['conditionImmunities', 'Immunités aux états'],
  ['senses', 'Sens'],
  ['languages', 'Langues'],
] as const
const moves = [
  ['fly', 'Vol'],
  ['swim', 'Nage'],
  ['climb', 'Escalade'],
  ['burrow', 'Fouissement'],
] as const

const empty: Dnd2024Profile = {
  abilities: {},
  skills: {},
  saves: {},
  proficiencies: [],
  movementM: {},
  attacks: [],
  features: [],
  resources: [],
  casting: [],
  resistances: [],
  vulnerabilities: [],
  immunities: [],
  conditionImmunities: [],
  senses: [],
  languages: [],
  armorMethod: null,
  initiativeOverride: null,
  proficiencyOverride: null,
  inventory: [],
  spells: [],
  slots: [],
}
const identity = {
  player: '',
  species: '',
  heritage: '',
  background: '',
  alignment: '',
  size: '',
  age: '',
  appearance: '',
  personality: '',
  motivations: '',
  relations: '',
  story: '',
  experience: null,
  classes: [],
}
const creature = {
  category: '',
  challenge: '',
  hpFormula: '',
  experience: null,
  tactics: '',
  treasure: '',
  habitat: '',
}
const vitality = {
  tempHp: null,
  deathSuccesses: null,
  deathFailures: null,
  heroicInspiration: null,
  exhaustion: null,
}
const money = { copper: 0, silver: 0, electrum: 0, gold: 0, platinum: 0 }

function Fields({
  fields,
  row,
  change,
}: {
  fields: Field[]
  row: Record<string, unknown>
  change: (key: string, value: Row[string]) => void
}) {
  return (
    <div className="combat-actions">
      {fields.map(({ key, label, kind, choices }) => (
        <label key={key}>
          {label}{' '}
          {choices ? (
            <select
              value={String(row[key] ?? '')}
              onChange={(event) => change(key, event.target.value || null)}
            >
              <option value="">Non renseigné</option>
              {choices.map(([value, name]) => (
                <option key={value} value={value}>
                  {name}
                </option>
              ))}
            </select>
          ) : kind === 'area' ? (
            <textarea
              value={String(row[key] ?? '')}
              onChange={(event) => change(key, event.target.value)}
            />
          ) : kind === 'bool' ? (
            <input
              type="checkbox"
              checked={row[key] === true}
              onChange={(event) => change(key, event.target.checked)}
            />
          ) : (
            <input
              type={kind === 'number' ? 'number' : 'text'}
              step={kind === 'number' ? 'any' : undefined}
              value={String(row[key] ?? '')}
              onChange={(event) => {
                const value = event.target.value
                change(
                  key,
                  kind === 'number'
                    ? value === ''
                      ? null
                      : Number(value)
                    : value,
                )
              }}
            />
          )}
        </label>
      ))}
    </div>
  )
}

function Rows({
  label,
  rows,
  change,
  fields,
  initial,
}: {
  label: string
  rows: Row[]
  change: (rows: Row[]) => void
  fields: Field[]
  initial: Row
}) {
  return (
    <section className="card studio-card">
      <h3>{label}</h3>
      {rows.map((row, index) => (
        <fieldset key={index}>
          <legend>{String(row.name || index + 1)}</legend>
          <Fields
            fields={fields}
            row={row}
            change={(key, value) =>
              change(
                rows.map((item, i) =>
                  i === index ? { ...item, [key]: value } : item,
                ),
              )
            }
          />
          <button
            type="button"
            onClick={() => change(rows.filter((_, i) => i !== index))}
          >
            Retirer
          </button>
        </fieldset>
      ))}
      <button type="button" onClick={() => change([...rows, { ...initial }])}>
        Ajouter · {label}
      </button>
    </section>
  )
}

export function DndSheet({
  campaign,
  kind,
  sheet,
  list,
  refresh,
}: {
  campaign: string
  kind: SheetKind
  sheet: Sheet
  list: Sheet[]
  refresh: () => Promise<void>
}) {
  const [profile, setProfile] = useState<Dnd2024Profile>(empty)
  const [ready, setReady] = useState(false)
  const [derived, setDerived] = useState<SheetProfile['derived']>()
  const [group, setGroup] = useState<
    {
      id: string
      name: string
      level: number | null
      profile: Dnd2024Profile
    }[]
  >([])
  const [tab, setTab] = useState('Vue générale')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState('')
  const [rest, setRest] = useState<{
    fingerprint: string
    changes: string[]
    request: {
      long: boolean
      eligible: boolean
      rolls: Record<string, number[]>
    }
  }>()
  const [discovered, setDiscovered] = useState<{ id: string; name: string }[]>(
    [],
  )
  const [treasure, setTreasure] = useState('')
  const [eligible, setEligible] = useState(false)
  const id = sheet.id
  useEffect(() => {
    let current = true
    void command<SheetProfile | null>('sheet_profile', { campaign, kind, id })
      .then((data) => {
        if (current) {
          setProfile(data?.profile ?? empty)
          setDerived(data?.derived)
          setReady(true)
        }
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [campaign, kind, id])
  useEffect(() => {
    if (tab !== 'Inventaire' || kind !== 'character') return
    let current = true
    void command<{ id: string; name: string }[]>('sheet_discoveries', {
      campaign,
    })
      .then((items) => {
        if (current) setDiscovered(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [tab, kind, campaign])
  function set<K extends keyof Dnd2024Profile>(
    key: K,
    value: Dnd2024Profile[K],
  ) {
    setRest(undefined)
    setProfile((old) => ({ ...old, [key]: value }))
  }
  type RowsKey =
    | 'attacks'
    | 'features'
    | 'resources'
    | 'casting'
    | 'inventory'
    | 'spells'
    | 'slots'
  function rows(key: RowsKey, label: string, initial: Row, fields: Field[]) {
    return (
      <Rows
        label={label}
        initial={initial}
        fields={fields}
        rows={profile[key] ?? []}
        change={(values) => setProfile((old) => ({ ...old, [key]: values }))}
      />
    )
  }
  function save() {
    setBusy(true)
    setError('')
    setNotice('')
    void command('sheet_save_profile', { campaign, kind, id, profile })
      .then(() =>
        command<SheetProfile>('sheet_profile', { campaign, kind, id }),
      )
      .then((data) => {
        setProfile(data.profile)
        setDerived(data.derived)
        setNotice('Profil enregistré.')
      })
      .catch((cause: unknown) => setError(errorMessage(cause)))
      .finally(() => setBusy(false))
  }
  const scoreFields = abilities.map(([key, label]) =>
    field(key, label, 'number'),
  )
  const checkFields = [
    { key: 'training', label: 'Maîtrise', choices: checks },
    field('adjustment', 'Ajustement', 'number'),
    field('explicitBonus', 'Bonus officiel saisi', 'number'),
  ]
  const allTabs = [
    'Vue générale',
    'Combat',
    'Capacités et dons',
    'Grimoire',
    'Inventaire',
    'Histoire et personnalité',
    'Repos',
    'Compendium',
  ]
  return (
    <section className="dnd-sheet">
      <h2>{sheet.name} · D&D 2024</h2>
      <p>
        CA {sheet.armorClass ?? '—'} · PV {sheet.hpCurrent ?? '—'} /{' '}
        {sheet.hpMax ?? '—'} · Vitesse {sheet.speedM ?? '—'} m · Maîtrise{' '}
        {derived?.proficiency ?? '—'}· Niveau total{' '}
        {derived?.totalLevel ?? sheet.level ?? '—'} · Initiative{' '}
        {derived?.initiative ?? '—'} · Perception passive{' '}
        {derived?.passivePerception ?? '—'}
      </p>
      <nav className="combat-actions" aria-label="Sections de la fiche">
        {allTabs
          .filter((name) => name !== 'Repos' || kind === 'character')
          .map((name) => (
            <button
              type="button"
              key={name}
              aria-pressed={tab === name}
              onClick={() => setTab(name)}
            >
              {name}
            </button>
          ))}
      </nav>
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {tab === 'Vue générale' && (
        <>
          {kind === 'character' ? (
            <>
              <Fields
                fields={[
                  ...identityFields,
                  field('experience', 'XP', 'number'),
                ]}
                row={profile.identity ?? identity}
                change={(key, value) =>
                  set('identity', {
                    ...(profile.identity ?? identity),
                    [key]: value,
                  })
                }
              />
              <Rows
                label="Classes"
                initial={{
                  name: '',
                  subclass: null,
                  level: 1,
                  hitDie: null,
                  hitDiceUsed: null,
                }}
                rows={profile.identity?.classes ?? []}
                fields={[
                  ...textFields([
                    ['name', 'Classe'],
                    ['subclass', 'Sous-classe'],
                  ]),
                  field('level', 'Niveau', 'number'),
                  field('hitDie', 'Dé de vie', 'number'),
                  field('hitDiceUsed', 'Dés dépensés', 'number'),
                ]}
                change={(classes) =>
                  set('identity', {
                    ...(profile.identity ?? identity),
                    classes: classes as NonNullable<
                      Dnd2024Profile['identity']
                    >['classes'],
                  })
                }
              />
            </>
          ) : (
            <Fields
              fields={[...creatureFields, field('experience', 'XP', 'number')]}
              row={profile.creature ?? creature}
              change={(key, value) =>
                set('creature', {
                  ...(profile.creature ?? creature),
                  [key]: value,
                })
              }
            />
          )}
          <div className="dnd-abilities">
            {scoreFields.map(({ key, label }) => (
              <label key={key} className="card">
                {label}
                <input
                  type="number"
                  min={1}
                  max={30}
                  value={profile.abilities[key as Ability] ?? ''}
                  onChange={(event) => {
                    const values = { ...profile.abilities }
                    if (event.target.value === '') delete values[key as Ability]
                    else values[key as Ability] = Number(event.target.value)
                    set('abilities', values)
                  }}
                />
                <span>
                  Modificateur enregistré{' '}
                  {derived?.modifiers[key as Ability] ?? '—'}
                </span>
              </label>
            ))}
          </div>
          {listNames.map(([key, label]) => (
            <label key={key}>
              {label}
              <textarea
                key={id + key + ready}
                defaultValue={profile[key].join('\n')}
                onBlur={(event) =>
                  set(
                    key,
                    event.target.value
                      .split('\n')
                      .map((line) => line.trim())
                      .filter(Boolean),
                  )
                }
              />
            </label>
          ))}
          <details>
            <summary>Compétences</summary>
            {(Object.entries(skillLabels) as [Skill, [string, Ability]][]).map(
              ([skill, [label]]) => (
                <fieldset key={skill}>
                  <legend>{label}</legend>
                  <Fields
                    fields={checkFields}
                    row={profile.skills[skill] ?? {}}
                    change={(key, value) =>
                      set('skills', {
                        ...profile.skills,
                        [skill]: {
                          training: null,
                          adjustment: null,
                          explicitBonus: null,
                          ...profile.skills[skill],
                          [key]: value,
                        },
                      })
                    }
                  />
                </fieldset>
              ),
            )}
          </details>
          <details>
            <summary>Sauvegardes</summary>
            {abilities.map(([ability, label]) => (
              <fieldset key={ability}>
                <legend>{label}</legend>
                <Fields
                  fields={checkFields}
                  row={profile.saves[ability] ?? {}}
                  change={(key, value) =>
                    set('saves', {
                      ...profile.saves,
                      [ability]: {
                        training: null,
                        adjustment: null,
                        explicitBonus: null,
                        ...profile.saves[ability],
                        [key]: value,
                      },
                    })
                  }
                />
              </fieldset>
            ))}
          </details>
        </>
      )}
      {tab === 'Combat' && (
        <>
          <Fields
            fields={[
              field('armorMethod', 'Méthode de calcul de CA'),
              field('initiativeOverride', 'Initiative explicite', 'number'),
              field(
                'proficiencyOverride',
                'Bonus de maîtrise explicite',
                'number',
              ),
            ]}
            row={{
              armorMethod: profile.armorMethod,
              initiativeOverride: profile.initiativeOverride,
              proficiencyOverride: profile.proficiencyOverride,
            }}
            change={(key, value) =>
              setProfile((old) => ({ ...old, [key]: value }))
            }
          />
          <Fields
            fields={moves.map(([key, label]) =>
              field(key, label + ' (m)', 'number'),
            )}
            row={profile.movementM}
            change={(key, value) => {
              const movement = { ...profile.movementM }
              if (value == null) delete movement[key as keyof typeof movement]
              else movement[key as keyof typeof movement] = Number(value)
              set('movementM', movement)
            }}
          />
          <Fields
            fields={[
              field('tempHp', 'PV temporaires', 'number'),
              field(
                'deathSuccesses',
                'Sauvegardes contre la mort réussies',
                'number',
              ),
              field(
                'deathFailures',
                'Sauvegardes contre la mort ratées',
                'number',
              ),
              field('heroicInspiration', 'Inspiration héroïque', 'bool'),
              field('exhaustion', 'Épuisement', 'number'),
            ]}
            row={profile.vitality ?? vitality}
            change={(key, value) =>
              set('vitality', {
                ...(profile.vitality ?? vitality),
                [key]: value,
              })
            }
          />
          {rows(
            'attacks',
            'Attaques',
            { name: '', ability: null, explicitBonus: null, damage: null },
            [
              field('name', 'Nom'),
              { key: 'ability', label: 'Caractéristique', choices: abilities },
              field('explicitBonus', 'Bonus saisi', 'number'),
              field('damage', 'Dégâts et notes'),
            ],
          )}
          <button
            type="button"
            onClick={() => {
              void Promise.all(
                list
                  .filter((other) => other.id !== id)
                  .map(async (other) => {
                    const extra = await command<SheetProfile | null>(
                      'sheet_profile',
                      { campaign, kind, id: other.id },
                    )
                    return extra
                      ? {
                          id: other.id,
                          name: other.name,
                          level: other.level,
                          profile: extra.profile,
                        }
                      : null
                  }),
              )
                .then((items) =>
                  setGroup(items.filter((item) => item !== null)),
                )
                .catch((cause: unknown) => setError(errorMessage(cause)))
            }}
          >
            Charger les profils du groupe
          </button>
          <DndRoll
            entries={[
              { id, name: sheet.name, level: sheet.level, profile },
              ...group,
            ]}
          />
        </>
      )}
      {tab === 'Capacités et dons' && (
        <>
          {rows(
            'resources',
            'Ressources',
            { name: '', maximum: null, remaining: null, recovery: null },
            [
              field('name', 'Nom'),
              field('maximum', 'Maximum', 'number'),
              field('remaining', 'Restant', 'number'),
              {
                key: 'recovery',
                label: 'Récupération',
                choices: [
                  ['short', 'Repos court ou long'],
                  ['long', 'Repos long'],
                  ['manual', 'Confirmation manuelle'],
                ],
              },
            ],
          )}
          {rows(
            'features',
            'Capacités',
            { name: '', description: '', category: null, resource: null },
            [
              field('name', 'Nom'),
              {
                key: 'category',
                label: 'Type',
                choices: [
                  ['trait', 'Trait'],
                  ['action', 'Action'],
                  ['bonus', 'Action bonus'],
                  ['reaction', 'Réaction'],
                  ['legendary', 'Légendaire'],
                  ['recharge', 'Recharge physique'],
                  ['feat', 'Don'],
                ],
              },
              {
                key: 'resource',
                label: 'Ressource liée',
                choices: profile.resources.map(({ name }) => [name, name]),
              },
              field('description', 'Description', 'area'),
            ],
          )}
        </>
      )}
      {tab === 'Grimoire' && (
        <>
          {derived?.casting?.map((row, index) => (
            <p key={index}>
              {row.name} · DD {row.saveDc ?? '—'} · Attaque magique{' '}
              {row.attackBonus ?? '—'}
            </p>
          ))}
          {rows(
            'casting',
            'Profils d’incantation',
            { name: '', ability: null, saveDc: null, attackBonus: null },
            [
              field('name', 'Nom'),
              { key: 'ability', label: 'Caractéristique', choices: abilities },
              field('saveDc', 'DD explicite', 'number'),
              field('attackBonus', 'Attaque magique explicite', 'number'),
            ],
          )}
          {rows(
            'spells',
            'Sorts',
            {
              name: '',
              level: null,
              school: '',
              castingTime: '',
              range: '',
              components: '',
              duration: '',
              concentration: false,
              ritual: false,
              state: '',
              description: '',
              source: null,
            },
            [
              field('name', 'Nom'),
              field('level', 'Niveau', 'number'),
              ...textFields([
                ['school', 'École'],
                ['castingTime', 'Temps d’incantation'],
                ['range', 'Portée'],
                ['components', 'Composantes'],
                ['duration', 'Durée'],
                ['state', 'Organisation'],
                ['source', 'Source'],
              ]),
              field('concentration', 'Concentration', 'bool'),
              field('ritual', 'Rituel', 'bool'),
              field('description', 'Description', 'area'),
            ],
          )}
          {rows(
            'slots',
            'Emplacements',
            { kind: 'standard', level: 1, maximum: 1, used: 0 },
            [
              {
                key: 'kind',
                label: 'Type',
                choices: [
                  ['standard', 'Classique'],
                  ['pact', 'Pacte'],
                ],
              },
              field('level', 'Niveau', 'number'),
              field('maximum', 'Maximum', 'number'),
              field('used', 'Dépensés', 'number'),
            ],
          )}
        </>
      )}
      {tab === 'Inventaire' && (
        <>
          {discovered.length > 0 && (
            <div className="combat-actions">
              <label>
                Découverte{' '}
                <select
                  value={treasure}
                  onChange={(event) => setTreasure(event.target.value)}
                >
                  <option value="">Choisir</option>
                  {discovered.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name}
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                disabled={!treasure || busy}
                onClick={() => {
                  if (
                    !window.confirm(
                      'Attribuer cette découverte au PJ ? Les modifications de brouillon doivent être enregistrées avant l’attribution.',
                    )
                  )
                    return
                  setBusy(true)
                  void command('sheet_grant_discovery', {
                    campaign,
                    id,
                    discovery: treasure,
                    confirmed: true,
                  })
                    .then(() =>
                      command<SheetProfile>('sheet_profile', {
                        campaign,
                        kind,
                        id,
                      }),
                    )
                    .then((data) => {
                      setProfile(data.profile)
                      setDerived(data.derived)
                      setTreasure('')
                      setNotice('Découverte attribuée.')
                    })
                    .catch((cause: unknown) => setError(errorMessage(cause)))
                    .finally(() => setBusy(false))
                }}
              >
                Attribuer la découverte
              </button>
            </div>
          )}
          <p>
            Valeur enregistrée · {derived?.moneyCopper ?? '—'} PC · poids{' '}
            {derived?.inventoryWeightKg ?? '—'} kg
          </p>
          <Fields
            fields={(
              [
                ['copper', 'PC'],
                ['silver', 'PA'],
                ['electrum', 'PE'],
                ['gold', 'PO'],
                ['platinum', 'PP'],
              ] as const
            ).map(([key, label]) => field(key, label, 'number'))}
            row={profile.money ?? money}
            change={(key, value) =>
              set('money', { ...(profile.money ?? money), [key]: value ?? 0 })
            }
          />
          {rows(
            'inventory',
            'Objets',
            {
              name: '',
              category: '',
              quantity: 1,
              weightKg: null,
              price: null,
              equipped: false,
              attuned: false,
              description: '',
            },
            [
              ...textFields([
                ['name', 'Nom'],
                ['category', 'Catégorie'],
              ]),
              field('quantity', 'Quantité', 'number'),
              field('weightKg', 'Poids unitaire (kg)', 'number'),
              field('price', 'Prix'),
              field('equipped', 'Équipé', 'bool'),
              field('attuned', 'Harmonisé', 'bool'),
              field('description', 'Description', 'area'),
            ],
          )}
        </>
      )}
      {tab === 'Histoire et personnalité' &&
        (kind === 'character' ? (
          <Fields
            fields={detailFields.map(([key, label]) =>
              field(key, label, 'area'),
            )}
            row={profile.identity ?? identity}
            change={(key, value) =>
              set('identity', {
                ...(profile.identity ?? identity),
                [key]: value,
              })
            }
          />
        ) : (
          <Fields
            fields={[
              field('habitat', 'Habitat', 'area'),
              field('tactics', 'Tactiques', 'area'),
              field('treasure', 'Trésor', 'area'),
            ]}
            row={profile.creature ?? creature}
            change={(key, value) =>
              set('creature', {
                ...(profile.creature ?? creature),
                [key]: value,
              })
            }
          />
        ))}
      {tab === 'Repos' && kind === 'character' && (
        <form
          onSubmit={(event) => {
            event.preventDefault()
            const fields = new FormData(event.currentTarget)
            const long =
              (event.nativeEvent as SubmitEvent).submitter?.getAttribute(
                'value',
              ) === 'long'
            const rolls: Record<string, number[]> = {}
            if (!long)
              for (const [name, value] of fields) {
                if (name.startsWith('dice-') && String(value).trim())
                  rolls[name.slice(5)] = String(value)
                    .trim()
                    .split(/[ ,]+/)
                    .map(Number)
              }
            const request = { long, eligible, rolls }
            setRest(undefined)
            setError('')
            setBusy(true)
            void command<{ fingerprint: string; changes: string[] }>(
              'sheet_rest',
              { campaign, id, request: { ...request, expected: null } },
            )
              .then((plan) => setRest({ ...plan, request }))
              .catch((cause: unknown) => setError(errorMessage(cause)))
              .finally(() => setBusy(false))
          }}
        >
          <p>
            Enregistre ta fiche avant le repos. Le MJ vérifie la durée, le délai
            depuis le repos précédent et les interruptions.
          </p>
          <label>
            <input
              type="checkbox"
              checked={eligible}
              onChange={(event) => {
                setEligible(event.target.checked)
                setRest(undefined)
              }}
            />{' '}
            Repos éligible confirmé
          </label>
          {profile.identity?.classes.map((item) => (
            <label key={item.name}>
              Dés physiques · {item.name}
              <input
                name={'dice-' + item.name}
                placeholder="4, 6"
                pattern="[0-9 ,]*"
                onChange={() => setRest(undefined)}
              />
            </label>
          ))}
          <div className="combat-actions">
            <button value="short" disabled={!eligible || busy}>
              Prévisualiser le repos court
            </button>
            <button value="long" disabled={!eligible || busy}>
              Prévisualiser le repos long
            </button>
          </div>
          {rest && (
            <div>
              <ul>
                {rest.changes.map((change) => (
                  <li key={change}>{change}</li>
                ))}
              </ul>
              <button
                type="button"
                disabled={busy}
                onClick={() => {
                  setBusy(true)
                  setError('')
                  void command('sheet_rest', {
                    campaign,
                    id,
                    request: { ...rest.request, expected: rest.fingerprint },
                  })
                    .then(() =>
                      Promise.all([
                        command<SheetProfile>('sheet_profile', {
                          campaign,
                          kind,
                          id,
                        }),
                        refresh(),
                      ]),
                    )
                    .then(([data]) => {
                      setProfile(data.profile)
                      setDerived(data.derived)
                      setRest(undefined)
                      setNotice('Repos enregistré.')
                    })
                    .catch((cause: unknown) => setError(errorMessage(cause)))
                    .finally(() => setBusy(false))
                }}
              >
                Confirmer le repos
              </button>
            </div>
          )}
        </form>
      )}
      {tab === 'Compendium' && (
        <Compendium
          onCopy={(entry) => {
            if (entry.kind === 'spell')
              set('spells', [
                ...(profile.spells ?? []),
                {
                  name: entry.name,
                  level: entry.level,
                  school: entry.school ?? '',
                  castingTime: entry.castingTime ?? '',
                  range: entry.range ?? '',
                  components: entry.components ?? '',
                  duration: entry.duration ?? '',
                  concentration: entry.concentration ?? false,
                  ritual: entry.ritual ?? false,
                  state: '',
                  description: entry.text.slice(0, 12000),
                  source: 'SRD 5.2.1 FR, p. ' + entry.page,
                },
              ])
            else
              set('features', [
                ...profile.features,
                {
                  name: entry.name,
                  description: entry.text.slice(0, 4000),
                  resource: null,
                },
              ])
            setNotice('Copie ajoutée au brouillon.')
          }}
        />
      )}
      <button type="button" disabled={busy || !ready} onClick={save}>
        Enregistrer le profil 2024
      </button>
    </section>
  )
}
