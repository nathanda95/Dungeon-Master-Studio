import type { SheetProfile } from './dnd2024'
import { DndRoll } from './DndRoll'
import { useEffect, useRef, useState } from 'react'
import { command, errorMessage } from './desktop'
import type { GmAudio } from './gm-audio'
import { useAudioAssets, type Collection } from './AudioStudio'
import { Encounters } from './Encounters'
import { CombatEffects, type Effect } from './CombatEffects'
import type { Sheet, SheetKind } from './Sheets'
import { SheetSummary } from './SheetReader'
import { Jukebox } from './Jukebox'

type Health = {
  hpCurrent: number | null
  hpMax: number | null
  hpTemp: number
}

type Participant = Health & {
  id: string
  name: string
  initiative: number | null
  armorClass: number | null
  speedM: number | null
  canUndoHealth: boolean
  characterId: string | null
  isPublic: boolean
  sheetSnapshotJson: Partial<Sheet> & { dnd2024?: SheetProfile }
  conditions: Effect[]
  concentration: Effect | null
}

type Fight = {
  id: string
  name: string
  status: 'preparing' | 'running' | 'suspended' | 'finished'
  activeParticipantId: string | null
  roundNumber: number
  campaignId: string
  privateNotes?: string
  audioPresetId?: string | null
  concentrationReminder: string | null
  participants: Participant[]
}

type HealthEvent = {
  id: string
  participant: string | null
  createdAtMs: number
  payloadJson: { entry?: string; before?: Health; after?: Health }
}

function showHealth(health?: Health) {
  return health
    ? (health.hpCurrent ?? '—') +
        '/' +
        (health.hpMax ?? '—') +
        ' (+' +
        health.hpTemp +
        ' temp.)'
    : '—'
}

const status = {
  preparing: 'En préparation',
  running: 'En cours',
  suspended: 'Suspendu',
  finished: 'Terminé',
}

const number = (data: FormData, key: string) => {
  const value = data.get(key)
  return value === '' || value === null ? null : Number(value)
}

export function Combat({ audio }: { audio: GmAudio }) {
  const { assets: audioAssets } = useAudioAssets()
  const [fights, setFights] = useState<Fight[]>([])
  const [selected, setSelected] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [sheetKind, setSheetKind] = useState<SheetKind>('character')
  const [runningCampaign, setRunningCampaign] = useState('')
  const [sheets, setSheets] = useState<Sheet[]>([])
  const [history, setHistory] = useState<HealthEvent[]>([])
  const [notice, setNotice] = useState('')
  const dragged = useRef<string | null>(null)
  const fight = fights.find(({ id }) => id === selected)
  const readOnly = fight?.status === 'finished'

  useEffect(() => {
    let current = true
    void Promise.all([
      command<Fight[]>('combat_list'),
      command<{ campaign: string | null }>('gm_projection'),
    ])
      .then(([list, scope]) => {
        if (!current) return
        setFights(list)
        setRunningCampaign(scope.campaign ?? '')
        setSelected(
          list.find((item) => item.status !== 'finished')?.id ??
            list[0]?.id ??
            '',
        )
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [])

  const campaign = fight?.campaignId
  useEffect(() => {
    if (!campaign) return
    let current = true
    void command<Sheet[]>('sheets_list', { campaign, kind: sheetKind })
      .then((items) => {
        if (current) setSheets(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [campaign, sheetKind])

  useEffect(() => {
    if (!fight) return
    let current = true
    void command<HealthEvent[]>('combat_health_history', { id: fight.id })
      .then((events) => {
        if (current) setHistory(events)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [fight])

  async function run(operation: () => Promise<void>) {
    setBusy(true)
    setError('')
    setNotice('')
    try {
      await operation()
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  function apply(kind: string, fields: Record<string, unknown> = {}) {
    if (!fight || busy || readOnly) return
    void run(async () => {
      const updated = await command<Fight>('combat_action', {
        id: fight.id,
        action: { kind, ...fields },
      })
      setFights((items) =>
        items.map((item) => (item.id === updated.id ? updated : item)),
      )
    })
  }

  function move(participant: string, target: number) {
    if (!fight) return
    const ids = fight.participants.map(({ id }) => id)
    const source = ids.indexOf(participant)
    if (source < 0 || target < 0 || target >= ids.length || source === target)
      return
    ids.splice(source, 1)
    ids.splice(target, 0, participant)
    apply('reorder', { ids })
  }

  return (
    <section className="dashboard">
      <h1 id="titre-espace-mj">Gestionnaire de combat</h1>
      {error && <p role="alert">{error}</p>}
      <form
        className="combat-actions"
        onSubmit={(event) => {
          event.preventDefault()
          const form = event.currentTarget
          const name = new FormData(form).get('name')
          void run(async () => {
            const id = await command<string>('combat_create', { name })
            setFights(await command<Fight[]>('combat_list'))
            setSelected(id)
            form.reset()
          })
        }}
      >
        <label>
          Nouveau combat <input name="name" required maxLength={120} />
        </label>
        <button disabled={busy}>Créer</button>
      </form>
      {fights.length > 0 && (
        <label>
          Combat{' '}
          <select
            value={selected}
            disabled={busy}
            onChange={(event) => setSelected(event.target.value)}
          >
            {fights.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name} · {status[item.status]}
              </option>
            ))}
          </select>
        </label>
      )}
      {fight?.privateNotes && (
        <details>
          <summary>Notes privées de la rencontre</summary>
          <p>{fight.privateNotes}</p>
        </details>
      )}
      {fight?.audioPresetId && (
        <button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const presets = await command<Collection[]>('audio_collections', {
                campaign: fight.campaignId,
                preset: true,
              })
              const preset = presets.find(
                (item) => item.id === fight.audioPresetId,
              )
              if (!preset) throw Error('Preset introuvable.')
              await audio.applyPreset(
                preset.tracks.map((track) => ({
                  ...track,
                  mimeType: audioAssets.find(
                    (asset) => asset.id === track.assetId,
                  )?.mimeType,
                })),
              )
            })
          }
        >
          Appliquer l’ambiance de la rencontre
        </button>
      )}
      {fight && (
        <fieldset className="combat-board" disabled={busy || readOnly}>
          <legend>
            {fight.name} · {status[fight.status]}
          </legend>
          <div className="combat-actions">
            <form
              key={fight.roundNumber}
              onSubmit={(event) => {
                event.preventDefault()
                apply('round', {
                  value: number(new FormData(event.currentTarget), 'round'),
                })
              }}
            >
              <label>
                Round{' '}
                <input
                  type="number"
                  name="round"
                  min={0}
                  required
                  defaultValue={fight.roundNumber}
                />
              </label>
              <button>Enregistrer le round</button>
            </form>
            {fight.status === 'running' ? (
              <>
                <button onClick={() => apply('previous')}>
                  Tour précédent
                </button>
                <button onClick={() => apply('next')}>Tour suivant</button>
                <button onClick={() => apply('suspend')}>Suspendre</button>
              </>
            ) : (
              <button
                disabled={fight.participants.length === 0}
                onClick={() => apply('start')}
              >
                {fight.status === 'suspended' ? 'Reprendre' : 'Démarrer'}
              </button>
            )}
            <button
              onClick={() => {
                if (
                  window.confirm(
                    'Terminer ce combat et conserver son état final ?',
                  )
                )
                  apply('finish')
              }}
            >
              Terminer
            </button>
          </div>
          <form
            className="combat-actions"
            onSubmit={(event) => {
              event.preventDefault()
              const data = new FormData(event.currentTarget)
              apply('add', {
                name: data.get('name'),
                initiative: number(data, 'initiative'),
              })
            }}
          >
            <label>
              Participant <input name="name" maxLength={120} required />
            </label>
            <label>
              Initiative manuelle <input name="initiative" type="number" />
            </label>
            <button>Ajouter</button>
            <button
              type="button"
              onClick={() => apply('sort')}
              disabled={fight.participants.length < 2}
            >
              Trier par initiative
            </button>
          </form>
          <form
            className="combat-actions"
            onSubmit={(event) => {
              event.preventDefault()
              const id = new FormData(event.currentTarget).get('sheet')
              void run(async () => {
                await command('sheet_add_to_combat', {
                  combat: fight.id,
                  kind: sheetKind,
                  id,
                })
                setFights(await command<Fight[]>('combat_list'))
              })
            }}
          >
            <label>
              Type de fiche{' '}
              <select
                value={sheetKind}
                onChange={(event) => {
                  setSheets([])
                  setSheetKind(event.target.value as SheetKind)
                }}
              >
                <option value="character">PJ</option>
                <option value="creature">Bestiaire</option>
              </select>
            </label>
            <label>
              Fiche{' '}
              <select key={sheetKind} name="sheet" required>
                <option value="">Choisir</option>
                {sheets.map((sheet) => (
                  <option value={sheet.id} key={sheet.id}>
                    {sheet.name}
                  </option>
                ))}
              </select>
            </label>
            <button disabled={!sheets.length}>Ajouter depuis la fiche</button>
          </form>
          <details>
            <summary>Affichage joueurs</summary>
            <form
              className="combat-actions"
              onSubmit={(event) => {
                event.preventDefault()
                const fields = new FormData(event.currentTarget)
                const hiding =
                  (event.nativeEvent as SubmitEvent).submitter?.getAttribute(
                    'value',
                  ) === 'hide'
                void run(async () => {
                  await command('projection_combat', {
                    id: hiding ? null : fight.id,
                    options: {
                      round: fields.has('round'),
                      active: fields.has('active'),
                      conditions: fields.has('conditions'),
                    },
                  })
                  setNotice(
                    hiding
                      ? 'Combat retiré de l’écran joueurs.'
                      : 'Ordre public affiché.',
                  )
                })
              }}
            >
              <label>
                <input type="checkbox" name="round" /> Round
              </label>
              <label>
                <input type="checkbox" name="active" /> Tour actif public
              </label>
              <label>
                <input type="checkbox" name="conditions" /> Conditions
                autorisées
              </label>
              <button disabled={fight.status !== 'running'}>
                Afficher l’ordre public
              </button>
              <button value="hide">Retirer de l’écran joueurs</button>
            </form>
          </details>
          {notice && <p role="status">{notice}</p>}
          {fight.concentrationReminder && (
            <p role="status">
              Concentration à vérifier pour {fight.concentrationReminder}.
            </p>
          )}
          {fight.participants.some(
            (item) => item.sheetSnapshotJson.dnd2024,
          ) && (
            <DndRoll
              entries={fight.participants.flatMap((item) =>
                item.sheetSnapshotJson.dnd2024
                  ? [
                      {
                        id: item.id,
                        name: item.name,
                        level: item.sheetSnapshotJson.level ?? null,
                        profile: item.sheetSnapshotJson.dnd2024.profile,
                      },
                    ]
                  : [],
              )}
            />
          )}
          <ol className="combat-order" aria-label="Ordre des participants">
            {fight.participants.map((person, index) => {
              const active = fight.activeParticipantId === person.id
              return (
                <li
                  key={person.id}
                  aria-current={active ? 'step' : undefined}
                  onDragOver={(event) => {
                    if (dragged.current && !busy && !readOnly)
                      event.preventDefault()
                  }}
                  onDrop={(event) => {
                    if (!dragged.current) return
                    event.preventDefault()
                    move(dragged.current, index)
                    dragged.current = null
                  }}
                >
                  <div className="combat-actions">
                    <button
                      type="button"
                      draggable={!busy && !readOnly}
                      onDragStart={(event) => {
                        dragged.current = person.id
                        event.dataTransfer.setData('text/plain', person.id)
                        event.dataTransfer.effectAllowed = 'move'
                      }}
                      onDragEnd={() => {
                        dragged.current = null
                      }}
                      aria-label={`Glisser ${person.name}`}
                    >
                      ↕
                    </button>
                    <strong>
                      {person.name}
                      {active ? ' · Tour actif' : ''}
                    </strong>
                    <button
                      disabled={index === 0}
                      onClick={() => move(person.id, index - 1)}
                      aria-label={`Monter ${person.name}`}
                    >
                      ↑
                    </button>
                    <button
                      disabled={index === fight.participants.length - 1}
                      onClick={() => move(person.id, index + 1)}
                      aria-label={`Descendre ${person.name}`}
                    >
                      ↓
                    </button>
                    <button
                      disabled={active}
                      onClick={() =>
                        apply('choose', { participant: person.id })
                      }
                    >
                      Choisir le tour
                    </button>
                    <button
                      onClick={() => {
                        if (
                          window.confirm(`Retirer ${person.name} du combat ?`)
                        )
                          apply('remove', { participant: person.id })
                      }}
                    >
                      Retirer
                    </button>
                  </div>
                  <label>
                    <input
                      type="checkbox"
                      checked={person.isPublic}
                      onChange={(event) =>
                        apply('visibility', {
                          participant: person.id,
                          public: event.target.checked,
                        })
                      }
                    />{' '}
                    Participant public
                  </label>
                  {person.sheetSnapshotJson.name && (
                    <details>
                      <summary>Consulter la fiche copiée</summary>
                      <SheetSummary
                        reading={
                          person.characterId
                            ? null
                            : person.sheetSnapshotJson.dnd2024
                        }
                        live={{
                          initiative: person.initiative,
                          temporaryHp: person.hpTemp,
                        }}
                        sheet={{
                          ...person.sheetSnapshotJson,
                          armorClass:
                            person.armorClass ??
                            person.sheetSnapshotJson.armorClass,
                          speedM:
                            person.speedM ?? person.sheetSnapshotJson.speedM,
                          hpCurrent: person.hpCurrent,
                          hpMax: person.hpMax,
                        }}
                      />
                      {person.sheetSnapshotJson.dnd2024 && (
                        <>
                          <DndRoll
                            entries={[
                              {
                                id: person.id,
                                name: person.name,
                                level: person.sheetSnapshotJson.level ?? null,
                                profile:
                                  person.sheetSnapshotJson.dnd2024.profile,
                              },
                            ]}
                          />
                          {person.characterId && (
                            <ul className="studio-list">
                              {person.sheetSnapshotJson.dnd2024.profile.features.map(
                                (feature, index) => (
                                  <li key={index}>
                                    <details>
                                      <summary>{feature.name}</summary>
                                      <p>{feature.description}</p>
                                    </details>
                                  </li>
                                ),
                              )}
                            </ul>
                          )}
                          {person.sheetSnapshotJson.dnd2024.profile.slots?.map(
                            (slot) => (
                              <form
                                key={slot.kind + slot.level + slot.used}
                                className="combat-actions"
                                onSubmit={(event) => {
                                  event.preventDefault()
                                  const form = new FormData(event.currentTarget)
                                  apply('spellSlot', {
                                    participant: person.id,
                                    pact: slot.kind === 'pact',
                                    level: slot.level,
                                    used: Number(form.get('used')),
                                  })
                                }}
                              >
                                <label>
                                  Emplacements{' '}
                                  {slot.kind === 'pact'
                                    ? 'de pacte'
                                    : 'classiques'}{' '}
                                  niveau {slot.level} · dépensés{' '}
                                  <input
                                    name="used"
                                    type="number"
                                    min={0}
                                    max={slot.maximum}
                                    required
                                    defaultValue={slot.used}
                                  />
                                </label>
                                <button>Valider les emplacements</button>
                              </form>
                            ),
                          )}
                          {person.sheetSnapshotJson.dnd2024.profile.resources.map(
                            (resource) => (
                              <form
                                key={resource.name + resource.remaining}
                                className="combat-actions"
                                onSubmit={(event) => {
                                  event.preventDefault()
                                  const form = new FormData(event.currentTarget)
                                  apply('resource', {
                                    participant: person.id,
                                    name: resource.name,
                                    remaining: Number(form.get('remaining')),
                                  })
                                }}
                              >
                                <label>
                                  {resource.name} · usages restants{' '}
                                  <input
                                    name="remaining"
                                    type="number"
                                    min={0}
                                    max={resource.maximum ?? undefined}
                                    required
                                    defaultValue={resource.remaining ?? ''}
                                  />
                                </label>
                                <button disabled={resource.maximum == null}>
                                  Valider les usages
                                </button>
                              </form>
                            ),
                          )}
                        </>
                      )}

                      {person.characterId && (
                        <button
                          onClick={() => {
                            if (
                              window.confirm(
                                'Reporter les PV actuels sur la fiche du PJ ?',
                              )
                            )
                              void run(async () => {
                                await command('sheet_commit_health', {
                                  participant: person.id,
                                  confirmed: true,
                                })
                                setNotice('PV reportés sur la fiche PJ.')
                              })
                          }}
                        >
                          Reporter les PV sur la fiche PJ
                        </button>
                      )}
                      <button
                        type="button"
                        onClick={(event) => {
                          const details = event.currentTarget.closest('details')
                          if (details) {
                            details.open = false
                            details.querySelector('summary')?.focus()
                          }
                        }}
                      >
                        Retour au combat
                      </button>
                    </details>
                  )}
                  <CombatEffects
                    conditions={person.conditions}
                    concentration={person.concentration}
                    save={(draft) =>
                      apply('effect', { participant: person.id, draft })
                    }
                    remove={(id, concentration) =>
                      apply('removeEffect', {
                        participant: person.id,
                        id,
                        concentration,
                      })
                    }
                  />
                  <form
                    key={person.initiative}
                    className="combat-actions"
                    onSubmit={(event) => {
                      event.preventDefault()
                      apply('initiative', {
                        participant: person.id,
                        value: number(
                          new FormData(event.currentTarget),
                          'initiative',
                        ),
                      })
                    }}
                  >
                    <label>
                      Initiative{' '}
                      <input
                        type="number"
                        name="initiative"
                        defaultValue={person.initiative ?? ''}
                      />
                    </label>
                    <button>Enregistrer l’initiative</button>
                  </form>
                  <form
                    key={JSON.stringify([
                      person.hpCurrent,
                      person.hpMax,
                      person.hpTemp,
                    ])}
                    className="combat-actions"
                    onSubmit={(event) => {
                      event.preventDefault()
                      const data = new FormData(event.currentTarget)
                      apply('health', {
                        participant: person.id,
                        value: {
                          hpCurrent: number(data, 'current'),
                          hpMax: number(data, 'max'),
                          hpTemp: number(data, 'temp'),
                        },
                      })
                    }}
                  >
                    <label>
                      PV{' '}
                      <input
                        type="number"
                        name="current"
                        defaultValue={person.hpCurrent ?? ''}
                      />
                    </label>
                    <label>
                      Maximum{' '}
                      <input
                        type="number"
                        min={0}
                        name="max"
                        defaultValue={person.hpMax ?? ''}
                      />
                    </label>
                    <label>
                      Temporaires{' '}
                      <input
                        type="number"
                        min={0}
                        name="temp"
                        required
                        defaultValue={person.hpTemp}
                      />
                    </label>
                    {person.hpCurrent === 0 && (
                      <span className="status">0 PV</span>
                    )}
                    <button>Enregistrer les PV</button>
                  </form>
                  <form
                    className="combat-actions"
                    onSubmit={(event) => {
                      event.preventDefault()
                      apply('adjust', {
                        participant: person.id,
                        delta: number(
                          new FormData(event.currentTarget),
                          'delta',
                        ),
                      })
                    }}
                  >
                    <label>
                      Variation des PV{' '}
                      <input type="number" name="delta" required />
                    </label>
                    <button disabled={person.hpCurrent === null}>
                      Appliquer
                    </button>
                    <button
                      type="button"
                      disabled={!person.canUndoHealth}
                      onClick={() =>
                        apply('undoHealth', { participant: person.id })
                      }
                    >
                      Annuler le dernier changement de PV
                    </button>
                  </form>
                </li>
              )
            })}
          </ol>
        </fieldset>
      )}
      {fight && history.length > 0 && (
        <details className="card studio-card">
          <summary>Historique des PV</summary>
          <ul className="studio-list">
            {history.map((event) => (
              <li key={event.id}>
                {new Date(event.createdAtMs).toLocaleTimeString('fr-FR')} ·{' '}
                {event.participant ?? 'Participant retiré'} ·{' '}
                {event.payloadJson.entry
                  ? 'Annulation'
                  : showHealth(event.payloadJson.before) +
                    ' → ' +
                    showHealth(event.payloadJson.after)}
              </li>
            ))}
          </ul>
        </details>
      )}
      {readOnly &&
        fight &&
        fight.participants.some((item) => item.characterId) && (
          <section className="card studio-card">
            <h2>PV à reporter sur les fiches PJ</h2>
            {notice && <p role="status">{notice}</p>}
            <ul className="studio-list">
              {fight.participants
                .filter((item) => item.characterId)
                .map((item) => (
                  <li key={item.id}>
                    {item.name} · {item.hpCurrent ?? 'PV non renseignés'}
                    <button
                      disabled={busy || item.hpCurrent === null}
                      onClick={() => {
                        if (
                          !window.confirm(
                            'Reporter les PV de ce combat terminé sur la fiche du PJ ?',
                          )
                        )
                          return
                        void run(async () => {
                          await command('sheet_commit_health', {
                            participant: item.id,
                            confirmed: true,
                          })
                          setNotice('PV reportés sur la fiche PJ.')
                        })
                      }}
                    >
                      Reporter les PV
                    </button>
                  </li>
                ))}
            </ul>
          </section>
        )}
      {runningCampaign && (
        <Encounters
          campaign={runningCampaign}
          onActivated={async (id) => {
            setFights(await command<Fight[]>('combat_list'))
            setSelected(id)
          }}
        />
      )}
      <Jukebox engine={audio} />
    </section>
  )
}
