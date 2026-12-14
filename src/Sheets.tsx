import { DndSheet } from './DndSheet'
import { Compendium } from './Compendium'
import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'
import { matchesSearch } from './library-search'

export type Campaign = {
  id: string
  name: string
  archived: boolean
  rulesetName?: string | null
  rulesetVersion?: string | null
}
export type SheetKind = 'character' | 'creature'
export type Sheet = {
  id: string
  name: string
  portraitAssetId: string | null
  level: number | null
  armorClass: number | null
  hpCurrent: number | null
  hpMax: number | null
  speedM: number | null
  privateNotes: string
  traits: string
  actions: string
}
type Asset = { id: string; name: string; mimeType: string }

export function nullableNumber(data: FormData, name: string) {
  const value = data.get(name)
  return typeof value === 'string' && value !== '' ? Number(value) : null
}

export function SheetSummary({ sheet }: { sheet: Partial<Sheet> }) {
  return (
    <dl className="sheet-summary">
      <dt>CA</dt>
      <dd>{sheet.armorClass ?? '—'}</dd>
      <dt>PV</dt>
      <dd>
        {sheet.hpCurrent ?? '—'} / {sheet.hpMax ?? '—'}
      </dd>
      <dt>Vitesse</dt>
      <dd>{sheet.speedM == null ? '—' : sheet.speedM + ' m'}</dd>
      {sheet.level != null && (
        <>
          <dt>Niveau</dt>
          <dd>{sheet.level}</dd>
        </>
      )}
      {sheet.traits && (
        <>
          <dt>Traits</dt>
          <dd>{sheet.traits}</dd>
        </>
      )}
      {sheet.actions && (
        <>
          <dt>Actions</dt>
          <dd>{sheet.actions}</dd>
        </>
      )}
      {sheet.privateNotes && (
        <>
          <dt>Notes privées</dt>
          <dd>{sheet.privateNotes}</dd>
        </>
      )}
    </dl>
  )
}

export function Sheets() {
  const [campaigns, setCampaigns] = useState<Campaign[]>([])
  const [campaign, setCampaign] = useState('')
  const [kind, setKind] = useState<SheetKind>('character')
  const [list, setList] = useState<Sheet[]>([])
  const [images, setImages] = useState<Asset[]>([])
  const [selected, setSelected] = useState('')
  const [query, setQuery] = useState('')
  const [portrait, setPortrait] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const sheet = list.find((item) => item.id === selected)

  useEffect(() => {
    void Promise.all([
      command<Campaign[]>('campaigns'),
      command<Asset[]>('assets'),
    ])
      .then(([campaigns, assets]) => {
        const active = campaigns.filter((item) => !item.archived)
        setCampaigns(active)
        setCampaign(active[0]?.id ?? '')
        setImages(assets.filter((item) => item.mimeType.startsWith('image/')))
      })
      .catch((cause: unknown) => setError(errorMessage(cause)))
  }, [])

  useEffect(() => {
    if (!campaign) return
    let current = true
    void command<Sheet[]>('sheets_list', { campaign, kind })
      .then((items) => {
        if (current) setList(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [campaign, kind])

  useEffect(() => {
    if (!sheet?.portraitAssetId) return
    let current = true
    let url = ''
    void command<ArrayBuffer>('library_thumbnail', {
      id: sheet.portraitAssetId,
    })
      .then((data) => {
        if (!current) return
        url = URL.createObjectURL(new Blob([data], { type: 'image/webp' }))
        setPortrait(url)
      })
      .catch(() => undefined)
    return () => {
      current = false
      if (url) URL.revokeObjectURL(url)
      setPortrait('')
    }
  }, [sheet?.portraitAssetId])

  async function run(operation: () => Promise<string | void>) {
    setBusy(true)
    setError('')
    try {
      const id = await operation()
      setList(await command<Sheet[]>('sheets_list', { campaign, kind }))
      setSelected(id ?? '')
    } catch (cause) {
      setError(errorMessage(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="dashboard">
      <h1 id="titre-espace-mj">Fiches PJ et bestiaire</h1>
      {error && <p role="alert">{error}</p>}
      <label>
        Campagne{' '}
        <select
          value={campaign}
          disabled={busy}
          onChange={(event) => {
            setList([])
            setSelected('')
            setCampaign(event.target.value)
          }}
        >
          {campaigns.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
      <label>
        Type{' '}
        <select
          value={kind}
          disabled={busy}
          onChange={(event) => {
            setList([])
            setSelected('')
            setKind(event.target.value as SheetKind)
          }}
        >
          <option value="character">Personnages joueurs</option>
          <option value="creature">Bestiaire personnalisé</option>
        </select>
      </label>
      <label>
        Rechercher{' '}
        <input
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
      </label>
      <label>
        Fiche{' '}
        <select
          value={selected}
          disabled={busy}
          onChange={(event) => setSelected(event.target.value)}
        >
          <option value="">Nouvelle fiche</option>
          {list
            .filter(
              (item) =>
                item.id === selected ||
                matchesSearch(query, [item.name, item.traits, item.actions]),
            )
            .map((item) => (
              <option key={item.id} value={item.id}>
                {item.name}
              </option>
            ))}
        </select>
      </label>
      {sheet && (
        <details open>
          <summary>{sheet.name}</summary>
          {portrait && (
            <img className="library-thumbnail" src={portrait} alt="" />
          )}
          <SheetSummary sheet={sheet} />
        </details>
      )}
      {campaign && (
        <section className="card studio-card">
          <h2>{selected ? 'Modifier la fiche' : 'Créer une fiche'}</h2>
          <form
            key={JSON.stringify([campaign, kind, sheet])}
            className="combat-actions"
            onSubmit={(event) => {
              event.preventDefault()
              const fields = new FormData(event.currentTarget)
              const clone =
                (event.nativeEvent as SubmitEvent).submitter?.getAttribute(
                  'value',
                ) === 'variant'
              void run(() =>
                command<string>('sheet_save', {
                  campaign,
                  kind,
                  draft: {
                    id: clone ? null : (sheet?.id ?? null),
                    sourceId: clone ? (sheet?.id ?? null) : null,
                    name: clone
                      ? String(fields.get('name')).slice(0, 110) + ' (variante)'
                      : fields.get('name'),
                    portraitAssetId: fields.get('portrait') || null,
                    level: nullableNumber(fields, 'level'),
                    armorClass: nullableNumber(fields, 'armor'),
                    hpCurrent: nullableNumber(fields, 'hp'),
                    hpMax: nullableNumber(fields, 'max'),
                    speedM: nullableNumber(fields, 'speed'),
                    privateNotes: fields.get('notes'),
                    traits: fields.get('traits'),
                    actions: fields.get('actions'),
                  },
                }),
              )
            }}
          >
            <label>
              Nom{' '}
              <input
                name="name"
                required
                maxLength={120}
                defaultValue={sheet?.name}
              />
            </label>
            <label>
              Portrait{' '}
              <select
                name="portrait"
                defaultValue={sheet?.portraitAssetId ?? ''}
              >
                <option value="">Sans portrait</option>
                {images.map((image) => (
                  <option key={image.id} value={image.id}>
                    {image.name}
                  </option>
                ))}
              </select>
            </label>
            {kind === 'character' && (
              <label>
                Niveau{' '}
                <input
                  name="level"
                  type="number"
                  min={0}
                  defaultValue={sheet?.level ?? ''}
                />
              </label>
            )}
            <label>
              CA{' '}
              <input
                name="armor"
                type="number"
                defaultValue={sheet?.armorClass ?? ''}
              />
            </label>
            {kind === 'character' && (
              <label>
                PV actuels{' '}
                <input
                  name="hp"
                  type="number"
                  defaultValue={sheet?.hpCurrent ?? ''}
                />
              </label>
            )}
            <label>
              PV maximum{' '}
              <input
                name="max"
                type="number"
                min={0}
                defaultValue={sheet?.hpMax ?? ''}
              />
            </label>
            <label>
              Vitesse (m){' '}
              <input
                name="speed"
                type="number"
                min={0}
                step="any"
                defaultValue={sheet?.speedM ?? ''}
              />
            </label>
            <label>
              Traits{' '}
              <textarea
                name="traits"
                maxLength={24000}
                defaultValue={sheet?.traits}
              />
            </label>
            <label>
              Actions{' '}
              <textarea
                name="actions"
                maxLength={24000}
                defaultValue={sheet?.actions}
              />
            </label>
            <label>
              Notes privées{' '}
              <textarea
                name="notes"
                maxLength={24000}
                defaultValue={sheet?.privateNotes}
              />
            </label>
            <button disabled={busy}>Enregistrer</button>
            {sheet && (
              <>
                <button disabled={busy} value="variant">
                  Créer une variante
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => {
                    if (window.confirm('Archiver cette fiche ?'))
                      void run(() =>
                        command('sheet_archive', {
                          campaign,
                          kind,
                          id: sheet.id,
                        }),
                      )
                  }}
                >
                  Archiver
                </button>
              </>
            )}
          </form>
        </section>
      )}
      {campaigns.find((entry) => entry.id === campaign)?.rulesetName ===
        'D&D 2024' &&
        sheet && (
          <DndSheet
            key={sheet.id}
            campaign={campaign}
            kind={kind}
            sheet={sheet}
            list={list}
            refresh={async () =>
              setList(await command<Sheet[]>('sheets_list', { campaign, kind }))
            }
          />
        )}
      {!sheet && (
        <details>
          <summary>Consulter le compendium SRD</summary>
          <Compendium
            onCopy={
              kind === 'creature' &&
              campaigns.find((entry) => entry.id === campaign)?.rulesetName ===
                'D&D 2024'
                ? (entry) => {
                    if (entry.kind !== 'creature') {
                      setError('Choisis un profil de créature à dupliquer.')
                      return
                    }
                    void run(() =>
                      command<string>('compendium_copy_creature', {
                        campaign,
                        id: entry.id,
                      }),
                    )
                  }
                : undefined
            }
          />
        </details>
      )}
    </section>
  )
}
