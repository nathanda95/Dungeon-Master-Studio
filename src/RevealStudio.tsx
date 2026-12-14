import { listen } from '@tauri-apps/api/event'
import { useEffect, useRef, useState, type PointerEvent } from 'react'
import { command, errorMessage } from './desktop'
import type { GmAudio } from './gm-audio'
import { preferences } from './preferences'
import {
  moveReveal,
  playRevealSequence,
  revealStyle,
  type Placement,
  type RevealStyle,
  type RevealAnimation,
} from './reveal-layout'
import { nullableNumber, type Campaign } from './Sheets'
import './reveal.css'

type Asset = { id: string; name: string; mimeType: string; byteSize: number }
type Definition = {
  id: string
  internalName: string
  imageAssetId: string
  soundAssetId: string | null
  publicName: string | null
  publicDescription: string | null
  title: string | null
  privateNotes: string
  style: RevealStyle
  animation: RevealAnimation
  titleMs: number
  durationMs: number | null
}
type Group = {
  id: string
  name: string
  title: string | null
  soundAssetId: string | null
  intervalMs: number
  titleMs: number
  definitions: string[]
}
type Catalog = { definitions: Definition[]; groups: Group[] }
type Scope = {
  campaign: string | null
  session: string | null
  scene: string | null
  epoch: string
  available: boolean
  hidden: boolean
  activeIds: string[]
}
type Discovery = Placement & {
  id: string
  imageAssetId: string
  publicName: string | null
  publicDescription: string | null
  createdAtMs: number
  depth: number
  pinned: boolean
  visibility: 'visible' | 'hidden' | 'removed'
}
type Source =
  | { kind: 'definition' | 'history'; id: string }
  | { kind: 'group'; id: string; selected: number[]; index: number }
type Receipt = { id: string; soundAssetId: string | null; epoch: string }
type Link = { id: string; group: boolean }

function AssetImage({ asset, alt = '' }: { asset: string; alt?: string }) {
  const [url, setUrl] = useState('')
  useEffect(() => {
    let current = true
    let resource = ''
    void command<ArrayBuffer>('preview_asset', { id: asset })
      .then((bytes) => {
        if (!current) return
        resource = URL.createObjectURL(new Blob([bytes]))
        setUrl(resource)
      })
      .catch(() => undefined)
    return () => {
      current = false
      if (resource) URL.revokeObjectURL(resource)
      setUrl('')
    }
  }, [asset])
  return url && <img src={url} alt={alt} />
}

export function RevealLinks({
  scene,
  catalog,
}: {
  scene: string
  catalog: Catalog
}) {
  const [links, setLinks] = useState<Link[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [source, setSource] = useState('')
  useEffect(() => {
    let current = true
    void command<Link[]>('reveal_scene_links', { scene })
      .then((items) => {
        if (current) setLinks(items)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [scene])
  const entries = [
    ...catalog.definitions.map((item) => ({
      id: item.id,
      name: item.internalName,
      group: false,
    })),
    ...catalog.groups.map((item) => ({
      id: item.id,
      name: item.name,
      group: true,
    })),
  ]
  function update(id: string, group: boolean, linked: boolean) {
    setBusy(true)
    void command('reveal_link_scene', { scene, id, group, linked })
      .then(() => command<Link[]>('reveal_scene_links', { scene }))
      .then((items) => {
        setLinks(items)
        setSource('')
        setError('')
      })
      .catch((cause: unknown) => setError(errorMessage(cause)))
      .finally(() => setBusy(false))
  }
  return (
    <details>
      <summary>Découvertes associées à la scène</summary>
      {error && <p role="alert">{error}</p>}
      <form
        className="combat-actions"
        onSubmit={(event) => {
          event.preventDefault()
          const item = entries.find((item) => item.id === source)
          if (item) update(item.id, item.group, true)
        }}
      >
        <label>
          Associer{' '}
          <select
            value={source}
            onChange={(event) => setSource(event.target.value)}
            required
          >
            <option value="">Choisir</option>
            {entries
              .filter((item) => !links.some((link) => link.id === item.id))
              .map((item) => (
                <option value={item.id} key={item.id}>
                  {item.group ? 'Groupe · ' : ''}
                  {item.name}
                </option>
              ))}
          </select>
        </label>
        <button disabled={busy || !source}>Associer</button>
      </form>
      <ul className="studio-list">
        {links.map((item) => (
          <li key={item.id}>
            {entries.find(({ id }) => id === item.id)?.name ??
              'Élément archivé'}
            <button
              disabled={busy}
              onClick={() => update(item.id, item.group, false)}
            >
              Dissocier
            </button>
          </li>
        ))}
      </ul>
    </details>
  )
}

function LayoutPreview({
  items,
  selected,
  select,
  commit,
}: {
  items: Discovery[]
  selected?: string
  select: (id: string) => void
  commit: (item: Discovery, placement: Placement) => void
}) {
  const host = useRef<HTMLDivElement>(null)
  const drag = useRef<{
    item: Discovery
    mode: 'move' | 'resize' | 'rotate'
    x: number
    y: number
    pointer: number
  }>(null)
  const [draft, setDraft] = useState<{ id: string; position: Placement }>()
  function start(
    event: PointerEvent<HTMLButtonElement>,
    item: Discovery,
    mode: 'move' | 'resize' | 'rotate',
  ) {
    if (!event.isPrimary || event.button !== 0) return
    event.currentTarget.setPointerCapture(event.pointerId)
    select(item.id)
    drag.current = {
      item,
      mode,
      x: event.clientX,
      y: event.clientY,
      pointer: event.pointerId,
    }
  }
  function move(event: PointerEvent<HTMLDivElement>, end: boolean) {
    const current = drag.current
    if (!current || current.pointer !== event.pointerId || !host.current) return
    const position = moveReveal(
      current.item,
      current.mode,
      event.clientX - current.x,
      event.clientY - current.y,
      host.current.getBoundingClientRect(),
    )
    if (end) {
      drag.current = null
      setDraft(undefined)
      if (event.clientX !== current.x || event.clientY !== current.y)
        commit(current.item, position)
    } else {
      setDraft({ id: current.item.id, position })
    }
  }
  return (
    <div
      ref={host}
      className="reveal-layout-preview"
      onPointerMove={(event) => move(event, false)}
      onPointerUp={(event) => move(event, true)}
      onPointerCancel={() => {
        drag.current = null
        setDraft(undefined)
      }}
    >
      <div className="reveal-layer">
        {items.map((item) => (
          <div
            key={item.id}
            className="reveal-card reveal-preview-item"
            data-selected={selected === item.id}
            style={revealStyle(
              draft?.id === item.id ? draft.position : item,
              item.depth,
            )}
          >
            <button
              className="reveal-drag"
              type="button"
              aria-label={'Déplacer ' + (item.publicName ?? 'la découverte')}
              onClick={() => select(item.id)}
              onPointerDown={(event) => start(event, item, 'move')}
            >
              <AssetImage asset={item.imageAssetId} />
            </button>
            {selected === item.id && (
              <div className="reveal-handles">
                <button
                  type="button"
                  aria-label="Tourner la découverte"
                  onPointerDown={(event) => start(event, item, 'rotate')}
                >
                  ↻
                </button>
                <button
                  type="button"
                  aria-label="Redimensionner la découverte"
                  onPointerDown={(event) => start(event, item, 'resize')}
                >
                  ↔
                </button>
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  )
}

export function RevealStudio({
  audio,
  compact = false,
}: {
  audio: GmAudio
  compact?: boolean
}) {
  const [campaigns, setCampaigns] = useState<Campaign[]>([])
  const [campaign, setCampaign] = useState('')
  const [scope, setScope] = useState<Scope>()
  const [assets, setAssets] = useState<Asset[]>([])
  const [catalog, setCatalog] = useState<Catalog>({
    definitions: [],
    groups: [],
  })
  const [history, setHistory] = useState<Discovery[]>([])
  const [definitionId, setDefinitionId] = useState('')
  const [groupId, setGroupId] = useState('')
  const [selection, setSelection] = useState<number[]>([])
  const [members, setMembers] = useState<string[]>([])
  const [image, setImage] = useState('')
  const [target, setTarget] = useState('')
  const [compared, setCompared] = useState<string[]>([])
  const [busy, setBusy] = useState(false)
  const [sequencing, setSequencing] = useState(false)
  const [notice, setNotice] = useState('')
  const [error, setError] = useState('')
  const abort = useRef<AbortController | null>(null)
  const sounds = useRef(new Set<string>())
  const definition = catalog.definitions.find(({ id }) => id === definitionId)
  const group = catalog.groups.find(({ id }) => id === groupId)
  const active = history.filter((item) => scope?.activeIds.includes(item.id))
  const current = active.find(({ id }) => id === target)
  const images = assets.filter((asset) => asset.mimeType.startsWith('image/'))
  const soundOptions = assets.filter(
    (asset) =>
      asset.mimeType.startsWith('audio/') && asset.byteSize <= 4 * 1024 * 1024,
  )
  const session = scope?.session
  const writable = Boolean(
    scope?.available && campaign === scope?.campaign && !scope.hidden,
  )

  useEffect(() => {
    let alive = true
    const load = () => {
      void command<Scope>('reveal_context')
        .then((state) => {
          if (alive) setScope(state)
        })
        .catch((cause: unknown) => {
          if (alive) setError(errorMessage(cause))
        })
    }
    load()
    void Promise.all([
      command<Campaign[]>('campaigns'),
      command<Asset[]>('assets'),
      command<Scope>('reveal_context'),
    ])
      .then(([campaigns, items, state]) => {
        if (!alive) return
        const options = campaigns.filter((entry) => !entry.archived)
        setCampaigns(options)
        setCampaign(state.campaign ?? options[0]?.id ?? '')
        setAssets(items)
      })
      .catch((cause: unknown) => {
        if (alive) setError(errorMessage(cause))
      })
    const timer = window.setInterval(load, 750)
    let unlisten: (() => void) | undefined
    void listen('dms-reveal-interrupt', () => {
      abort.current?.abort()
      sounds.current.forEach((key) => audio.stopEffect(key))
      sounds.current.clear()
      load()
    })
      .then((stop) => {
        if (alive) unlisten = stop
        else stop()
      })
      .catch((cause: unknown) => {
        if (alive) setError(errorMessage(cause))
      })
    return () => {
      alive = false
      abort.current?.abort()
      window.clearInterval(timer)
      unlisten?.()
    }
  }, [audio])

  useEffect(() => {
    if (!campaign) return
    let alive = true
    void command<Catalog>('reveal_catalog', { campaign })
      .then((result) => {
        if (alive) setCatalog(result)
      })
      .catch((cause: unknown) => {
        if (alive) setError(errorMessage(cause))
      })
    return () => {
      alive = false
    }
  }, [campaign])

  useEffect(() => {
    if (!session) return
    let alive = true
    const load = () => {
      void command<Discovery[]>('reveal_history', { session })
        .then((history) => {
          if (alive) setHistory(history)
        })
        .catch((cause: unknown) => {
          if (alive) setError(errorMessage(cause))
        })
    }
    load()
    const timer = window.setInterval(load, 1000)
    return () => {
      alive = false
      window.clearInterval(timer)
    }
  }, [session])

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

  function edit(edit: Record<string, unknown>) {
    if (!scope?.available || busy || sequencing) return
    void run(async () => {
      await command('reveal_edit', { expected: scope.epoch, edit })
      if (session)
        setHistory(await command<Discovery[]>('reveal_history', { session }))
      setScope(await command<Scope>('reveal_context'))
    })
  }

  async function publish(
    source: Source,
    expected: string,
    signal: AbortSignal,
  ) {
    const receipt = await command<Receipt>('reveal_publish', {
      source,
      expected,
      reduced:
        preferences().reducedMotion ||
        window.matchMedia('(prefers-reduced-motion: reduce)').matches,
    })
    setTarget(receipt.id)
    if (!receipt.soundAssetId || signal.aborted) return
    const live = await command<Scope>('reveal_context')
    if (!live.available || live.epoch !== receipt.epoch || signal.aborted)
      return
    const key = 'reveal:' + receipt.id
    sounds.current.add(key)
    void audio
      .triggerEffect(key, receipt.soundAssetId, 1, 'ignore')
      .catch((cause: unknown) => setError(errorMessage(cause)))
      .finally(() => {
        window.setTimeout(() => sounds.current.delete(key), 30_000)
      })
  }

  function reveal(source: Source, length = 1, interval = 0) {
    if (!scope || !writable || busy || sequencing) return
    const controller = new AbortController()
    abort.current = controller
    setSequencing(true)
    void run(async () => {
      try {
        await playRevealSequence(length, interval, controller.signal, (index) =>
          publish(
            source.kind === 'group' ? { ...source, index } : source,
            scope.epoch,
            controller.signal,
          ),
        )
        setNotice(
          controller.signal.aborted
            ? 'Séquence interrompue.'
            : 'Découverte publiée.',
        )
      } finally {
        if (session)
          setHistory(await command<Discovery[]>('reveal_history', { session }))
        setScope(await command<Scope>('reveal_context'))
      }
    }).finally(() => {
      if (abort.current === controller) abort.current = null
      setSequencing(false)
    })
  }

  function selectDefinition(id: string, entries = catalog.definitions) {
    setDefinitionId(id)
    setImage(entries.find((item) => item.id === id)?.imageAssetId ?? '')
  }

  return (
    <section className={compact ? 'reveal-regie' : 'dashboard reveal-studio'}>
      {compact ? (
        <h2>Révélations</h2>
      ) : (
        <h1 id="titre-espace-mj">Révélations narratives</h1>
      )}
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      <label>
        Campagne{' '}
        <select
          value={campaign}
          disabled={busy}
          onChange={(event) => {
            setCatalog({ definitions: [], groups: [] })
            selectDefinition('')
            setGroupId('')
            setMembers([])
            setSelection([])
            setCampaign(event.target.value)
          }}
        >
          <option value="">Choisir</option>
          {campaigns.map((option) => (
            <option key={option.id} value={option.id}>
              {option.name}
            </option>
          ))}
        </select>
      </label>
      {campaign && (
        <details open={!compact} className="card studio-card">
          <summary>Préparer des découvertes</summary>
          <label>
            Découverte{' '}
            <select
              value={definitionId}
              disabled={busy}
              onChange={(event) => selectDefinition(event.target.value)}
            >
              <option value="">Nouvelle découverte</option>
              {catalog.definitions.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.internalName}
                </option>
              ))}
            </select>
          </label>
          <form
            className="combat-actions"
            key={JSON.stringify(definition)}
            onSubmit={(event) => {
              event.preventDefault()
              const data = new FormData(event.currentTarget)
              void run(async () => {
                const id = await command<string>('reveal_save', {
                  campaign,
                  draft: {
                    id: definitionId || null,
                    internalName: data.get('internal'),
                    imageAssetId: image,
                    soundAssetId: data.get('sound') || null,
                    publicName: data.get('public'),
                    publicDescription: data.get('description'),
                    title: data.get('title'),
                    titleMs: Number(data.get('titleMs')),
                    privateNotes: data.get('notes'),
                    style: data.get('style'),
                    animation: data.get('animation'),
                    durationMs: nullableNumber(data, 'duration'),
                  },
                })
                const refreshed = await command<Catalog>('reveal_catalog', {
                  campaign,
                })
                setCatalog(refreshed)
                selectDefinition(id, refreshed.definitions)
              })
            }}
          >
            <label>
              Image{' '}
              <select
                value={image}
                required
                onChange={(event) => setImage(event.target.value)}
              >
                <option value="">Choisir</option>
                {images.map((asset) => (
                  <option key={asset.id} value={asset.id}>
                    {asset.name}
                  </option>
                ))}
              </select>
            </label>
            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void run(async () => {
                  await command('import_assets')
                  const refreshed = await command<Asset[]>('assets')
                  const fresh = refreshed.filter(
                    (item) =>
                      !assets.some(({ id }) => id === item.id) &&
                      item.mimeType.startsWith('image/'),
                  )
                  setAssets(refreshed)
                  if (fresh.length) setImage(fresh[0].id)
                })
              }
            >
              Importer une image
            </button>
            <label>
              Nom interne{' '}
              <input
                name="internal"
                maxLength={120}
                defaultValue={definition?.internalName}
              />
            </label>
            <label>
              Nom public{' '}
              <input
                name="public"
                maxLength={120}
                defaultValue={definition?.publicName ?? ''}
              />
            </label>
            <label>
              Description publique{' '}
              <input
                name="description"
                maxLength={500}
                defaultValue={definition?.publicDescription ?? ''}
              />
            </label>
            <label>
              Titre{' '}
              <input
                name="title"
                maxLength={120}
                defaultValue={definition?.title ?? ''}
              />
            </label>
            <label>
              Titre (ms){' '}
              <input
                name="titleMs"
                type="number"
                required
                min={500}
                max={60000}
                defaultValue={definition?.titleMs ?? 3000}
              />
            </label>
            <label>
              Notes privées{' '}
              <textarea
                name="notes"
                maxLength={24000}
                defaultValue={definition?.privateNotes ?? ''}
              />
            </label>
            <label>
              Style{' '}
              <select
                name="style"
                defaultValue={definition?.style ?? preferences().revealStyle}
              >
                <option value="raw">Brut</option>
                <option value="shadow">Ombre</option>
                <option value="frame">Cadre</option>
              </select>
            </label>
            <label>
              Entrée{' '}
              <select
                name="animation"
                defaultValue={
                  definition?.animation ?? preferences().revealAnimation
                }
              >
                <option value="drop">Glissement</option>
                <option value="instant">Instantanée</option>
                <option value="fade">Fondu</option>
              </select>
            </label>
            <label>
              Durée optionnelle (ms){' '}
              <input
                name="duration"
                type="number"
                min={500}
                max={3600000}
                defaultValue={definition?.durationMs ?? ''}
              />
            </label>
            <label>
              Son{' '}
              <select
                name="sound"
                defaultValue={definition?.soundAssetId ?? ''}
              >
                <option value="">Sans son</option>
                {soundOptions.map((asset) => (
                  <option key={asset.id} value={asset.id}>
                    {asset.name}
                  </option>
                ))}
              </select>
            </label>
            <button disabled={busy || !image}>Enregistrer</button>
            {definition && (
              <button
                type="button"
                disabled={busy}
                onClick={() => {
                  if (!window.confirm('Archiver cette définition ?')) return
                  void run(async () => {
                    await command('reveal_archive', {
                      campaign,
                      id: definition.id,
                      group: false,
                    })
                    setCatalog(
                      await command<Catalog>('reveal_catalog', { campaign }),
                    )
                    selectDefinition('')
                  })
                }}
              >
                Archiver
              </button>
            )}
          </form>
          {image && (
            <div className="reveal-private-image" aria-label="Aperçu privé">
              <AssetImage asset={image} />
            </div>
          )}
          {definition && (
            <button
              disabled={!writable || busy}
              onClick={() => reveal({ kind: 'definition', id: definition.id })}
            >
              Révéler l’image
            </button>
          )}
          {scope?.scene && scope.campaign === campaign && (
            <RevealLinks
              key={scope.scene}
              scene={scope.scene}
              catalog={catalog}
            />
          )}
        </details>
      )}
      {campaign && (
        <details className="card studio-card">
          <summary>Groupes de découvertes</summary>
          <label>
            Groupe{' '}
            <select
              value={groupId}
              disabled={busy}
              onChange={(event) => {
                const id = event.target.value
                const item = catalog.groups.find((item) => item.id === id)
                setGroupId(id)
                setMembers(item?.definitions ?? [])
                setSelection([])
              }}
            >
              <option value="">Nouveau groupe</option>
              {catalog.groups.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
          <details open={!group} key={group?.id ?? 'new-group'}>
            <summary>
              {group ? 'Modifier le groupe' : 'Composer un groupe'}
            </summary>
            <form
              key={JSON.stringify(group)}
              onSubmit={(event) => {
                event.preventDefault()
                const data = new FormData(event.currentTarget)
                void run(async () => {
                  const id = await command<string>('reveal_save_group', {
                    campaign,
                    draft: {
                      id: groupId || null,
                      name: data.get('name'),
                      title: data.get('title'),
                      soundAssetId: data.get('sound') || null,
                      intervalMs: Number(data.get('interval')),
                      titleMs: Number(data.get('titleMs')),
                      definitions: members,
                    },
                  })
                  setCatalog(
                    await command<Catalog>('reveal_catalog', { campaign }),
                  )
                  setGroupId(id)
                  setSelection([])
                })
              }}
            >
              <div className="combat-actions">
                <label>
                  Nom du groupe{' '}
                  <input
                    name="name"
                    required
                    maxLength={120}
                    defaultValue={group?.name ?? ''}
                  />
                </label>
                <label>
                  Titre{' '}
                  <input
                    name="title"
                    maxLength={120}
                    defaultValue={group?.title ?? ''}
                  />
                </label>
                <label>
                  Titre (ms){' '}
                  <input
                    name="titleMs"
                    type="number"
                    required
                    min={500}
                    max={60000}
                    defaultValue={group?.titleMs ?? 3000}
                  />
                </label>
                <label>
                  Intervalle (ms){' '}
                  <input
                    name="interval"
                    type="number"
                    required
                    min={0}
                    max={10000}
                    defaultValue={group?.intervalMs ?? 250}
                  />
                </label>
                <label>
                  Son unique{' '}
                  <select name="sound" defaultValue={group?.soundAssetId ?? ''}>
                    <option value="">Sans son</option>
                    {soundOptions.map((item) => (
                      <option key={item.id} value={item.id}>
                        {item.name}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
              <ol className="studio-list">
                {members.map((id, index) => (
                  <li key={index}>
                    <select
                      aria-label={'Découverte ' + (index + 1)}
                      required
                      value={id}
                      onChange={(event) =>
                        setMembers((values) =>
                          values.map((value, i) =>
                            i === index ? event.target.value : value,
                          ),
                        )
                      }
                    >
                      <option value="">Choisir</option>
                      {catalog.definitions.map((item) => (
                        <option key={item.id} value={item.id}>
                          {item.internalName}
                        </option>
                      ))}
                    </select>
                    <button
                      type="button"
                      disabled={index === 0}
                      onClick={() =>
                        setMembers((values) =>
                          values.map((value, i) =>
                            i === index
                              ? values[index - 1]
                              : i === index - 1
                                ? id
                                : value,
                          ),
                        )
                      }
                    >
                      Monter
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        setMembers((values) =>
                          values.filter((_, i) => i !== index),
                        )
                      }
                    >
                      Retirer
                    </button>
                  </li>
                ))}
              </ol>
              <button
                type="button"
                disabled={members.length >= 60}
                onClick={() => setMembers((values) => [...values, ''])}
              >
                Ajouter une image
              </button>
              <button disabled={busy || !members.length}>
                Enregistrer le groupe
              </button>
              {group && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => {
                    if (!window.confirm('Archiver ce groupe ?')) return
                    void run(async () => {
                      await command('reveal_archive', {
                        campaign,
                        id: group.id,
                        group: true,
                      })
                      setCatalog(
                        await command<Catalog>('reveal_catalog', { campaign }),
                      )
                      setGroupId('')
                      setMembers([])
                      setSelection([])
                    })
                  }}
                >
                  Archiver le groupe
                </button>
              )}
            </form>
          </details>
          {group && (
            <>
              <ul className="studio-list">
                {group.definitions.map((id, index) => (
                  <li key={index}>
                    <label>
                      <input
                        type="checkbox"
                        checked={selection.includes(index)}
                        onChange={(event) =>
                          setSelection((selected) =>
                            event.target.checked
                              ? [...selected, index].sort((a, b) => a - b)
                              : selected.filter((item) => item !== index),
                          )
                        }
                      />
                      {
                        catalog.definitions.find((item) => item.id === id)
                          ?.internalName
                      }
                    </label>
                  </li>
                ))}
              </ul>
              <button
                disabled={!writable || busy || !selection.length}
                onClick={() =>
                  reveal(
                    {
                      kind: 'group',
                      id: group.id,
                      selected: selection,
                      index: 0,
                    },
                    selection.length,
                    group.intervalMs,
                  )
                }
              >
                Révéler la sélection
              </button>
              <button
                disabled={!writable || busy || !group.definitions.length}
                onClick={() =>
                  reveal(
                    {
                      kind: 'group',
                      id: group.id,
                      selected: group.definitions.map((_, i) => i),
                      index: 0,
                    },
                    group.definitions.length,
                    group.intervalMs,
                  )
                }
              >
                Révéler tout le groupe
              </button>
              {sequencing && (
                <button onClick={() => abort.current?.abort()}>
                  Interrompre la séquence
                </button>
              )}
            </>
          )}
        </details>
      )}
      {session && (
        <section className="card studio-card">
          <h2>Disposition et historique</h2>
          {!scope?.available && (
            <p>
              La diffusion est indisponible. L’historique reste consultable en
              privé.
            </p>
          )}
          <div className="combat-actions">
            <button
              disabled={!scope?.available || busy}
              onClick={() => edit({ kind: 'layer', hidden: !scope?.hidden })}
            >
              {scope?.hidden ? 'Rétablir les images' : 'Masquer les images'}
            </button>
            {scope?.available &&
              !active.length &&
              history.some((item) => item.visibility !== 'removed') && (
                <button
                  disabled={busy}
                  onClick={() => {
                    if (
                      !window.confirm(
                        'Reprendre la disposition de la scène et les images épinglées ?',
                      )
                    )
                      return
                    void run(async () => {
                      await command('reveal_resume', { expected: scope.epoch })
                      setScope(await command<Scope>('reveal_context'))
                    })
                  }}
                >
                  Reprendre la dernière disposition
                </button>
              )}

            <button
              disabled={!scope?.available || !active.length || busy}
              onClick={() => {
                if (
                  window.confirm('Retirer les découvertes de l’écran joueurs ?')
                )
                  edit({ kind: 'removeAll' })
              }}
            >
              Tout retirer
            </button>
          </div>
          {active.length > 0 && (
            <>
              <LayoutPreview
                items={active.filter((item) => item.visibility === 'visible')}
                selected={target}
                select={setTarget}
                commit={(item, placement) =>
                  edit({
                    kind: 'transform',
                    id: item.id,
                    depth: item.depth,
                    placement,
                  })
                }
              />
              <label>
                Image active{' '}
                <select
                  value={target}
                  onChange={(event) => setTarget(event.target.value)}
                >
                  <option value="">Choisir</option>
                  {active.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.publicName ??
                        assets.find(({ id }) => id === item.imageAssetId)
                          ?.name ??
                        'Découverte'}
                    </option>
                  ))}
                </select>
              </label>
            </>
          )}
          {current && (
            <form
              className="combat-actions"
              key={JSON.stringify(current)}
              onSubmit={(event) => {
                event.preventDefault()
                const data = new FormData(event.currentTarget)
                edit({
                  kind: 'transform',
                  id: current.id,
                  depth: Number(data.get('depth')),
                  placement: {
                    x: Number(data.get('x')),
                    y: Number(data.get('y')),
                    size: Number(data.get('size')),
                    rotation: Number(data.get('rotation')),
                  },
                })
              }}
            >
              <label>
                Centre X{' '}
                <input
                  type="number"
                  name="x"
                  min={0}
                  max={1}
                  step="any"
                  required
                  defaultValue={current.x}
                />
              </label>
              <label>
                Centre Y{' '}
                <input
                  type="number"
                  name="y"
                  min={0}
                  max={1}
                  step="any"
                  required
                  defaultValue={current.y}
                />
              </label>
              <label>
                Taille{' '}
                <input
                  type="number"
                  name="size"
                  min={0.05}
                  max={1.5}
                  step="any"
                  required
                  defaultValue={current.size}
                />
              </label>
              <label>
                Rotation{' '}
                <input
                  type="number"
                  name="rotation"
                  min={-180}
                  max={180}
                  step="any"
                  required
                  defaultValue={current.rotation}
                />
              </label>
              <label>
                Profondeur{' '}
                <input
                  type="number"
                  name="depth"
                  min={-500}
                  max={5000}
                  required
                  defaultValue={current.depth}
                />
              </label>
              <button disabled={!scope?.available || busy}>
                Appliquer la disposition
              </button>
              <button
                type="button"
                disabled={!scope?.available || busy}
                onClick={() =>
                  edit({ kind: 'pin', id: current.id, pinned: !current.pinned })
                }
              >
                {current.pinned ? 'Désépingler' : 'Épingler'}
              </button>
              <button
                type="button"
                disabled={!scope?.available || busy}
                onClick={() =>
                  edit({
                    kind: 'visibility',
                    id: current.id,
                    visible: current.visibility !== 'visible',
                  })
                }
              >
                {current.visibility === 'visible' ? 'Masquer' : 'Rétablir'}
              </button>
              <button
                type="button"
                disabled={!scope?.available || busy}
                onClick={() => edit({ kind: 'remove', id: current.id })}
              >
                Retirer
              </button>
            </form>
          )}
          <details>
            <summary>Historique privé</summary>
            <div className="reveal-comparison">
              {compared.map((id) => {
                const item = history.find((item) => item.id === id)
                return (
                  item && (
                    <figure key={id}>
                      <AssetImage
                        asset={item.imageAssetId}
                        alt={item.publicName ?? ''}
                      />
                      <figcaption>{item.publicName ?? 'Découverte'}</figcaption>
                    </figure>
                  )
                )
              })}
            </div>
            <ul className="studio-list">
              {history.map((item) => (
                <li key={item.id}>
                  <label>
                    <input
                      type="checkbox"
                      disabled={
                        !compared.includes(item.id) && compared.length >= 3
                      }
                      checked={compared.includes(item.id)}
                      onChange={(event) =>
                        setCompared((values) =>
                          event.target.checked
                            ? [...values, item.id]
                            : values.filter((value) => value !== item.id),
                        )
                      }
                    />
                    Comparer{' '}
                    {item.publicName ??
                      assets.find(({ id }) => id === item.imageAssetId)?.name ??
                      'la découverte'}
                  </label>
                  <time>
                    {new Date(item.createdAtMs).toLocaleString('fr-FR')}
                  </time>
                  <button
                    disabled={!writable || busy}
                    onClick={() => reveal({ kind: 'history', id: item.id })}
                  >
                    Rediffuser
                  </button>
                </li>
              ))}
            </ul>
          </details>
        </section>
      )}
    </section>
  )
}
