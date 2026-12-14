import { preferences, savePreferences } from './preferences'
import { useEffect, useRef, useState } from 'react'
import { command, errorMessage, needsConfirmation } from './desktop'
import {
  clampCamera,
  gridDistance,
  transform,
  zoomAt,
  type Camera,
  type Grid,
  type MapView,
  type Point,
  type Stroke,
} from './map-geometry'
import { GridEditor, TokenEditor, type Layers } from './MapLayers'
import { MapRenderer } from './MapRenderer'
import { decodeMap } from './map-image-cache'
import { Control } from './obsidian'

type PrivateView = MapView & {
  cursor: number
  count: number
  grid: Grid | null
}
type Edit =
  | { action: 'undo' | 'redo' }
  | { action: 'add'; stroke: Stroke; confirmed: boolean }
type Tool = 'pan' | 'brush' | 'rectangle' | 'polygon' | 'measure' | 'tokens'

export function MapWorkspace({
  sceneId,
  assetId,
  url,
}: {
  sceneId: string
  assetId: string
  url: string
}) {
  const [view, setView] = useState<PrivateView>()
  const [image, setImage] = useState<HTMLImageElement>()
  const [error, setError] = useState('')
  const [tool, setTool] = useState<Tool>('pan')
  const [mode, setMode] = useState<Stroke['mode']>('reveal')
  const [radius, setRadius] = useState(32)
  const [opacity, setOpacity] = useState(() => preferences().fogOpacity)
  const [follow, setFollow] = useState(false)
  const [draft, setDraft] = useState<Stroke>()
  const [busy, setBusy] = useState(false)
  const [measurement, setMeasurement] = useState<[Point, Point]>()
  const measuring = useRef<Point | null>(null)
  const [layers, setLayers] = useState<Layers>({ tokens: [], annotations: [] })
  const [selected, setSelected] = useState<string>()
  const [point, setPoint] = useState<Point>()
  const [snap, setSnap] = useState(false)
  const moving = useRef<{ id: string; offset: Point } | null>(null)
  const drawing = useRef<Stroke | undefined>(undefined)
  const pan = useRef<{ from: Point; camera: Camera } | undefined>(undefined)
  const camera = useRef<Camera | undefined>(undefined)
  const timer = useRef<number | undefined>(undefined)
  const writes = useRef<Promise<void>>(Promise.resolve())

  useEffect(() => {
    let active = true
    void command<PrivateView>('map_view', { sceneId })
      .then((view) => {
        if (active) {
          camera.current = view.camera
          setView(view)
        }
      })
      .catch((error: unknown) => {
        if (active) setError(errorMessage(error))
      })
    return () => {
      active = false
    }
  }, [sceneId])

  useEffect(() => {
    let active = true
    void decodeMap(assetId, url)
      .then((media) => {
        if (active) setImage(media)
      })
      .catch(() => {
        if (active) setError('La carte est illisible.')
      })
    return () => {
      active = false
    }
  }, [assetId, url])

  function persist(next: Camera, send: boolean) {
    window.clearTimeout(timer.current)
    timer.current = undefined
    writes.current = writes.current
      .then(() => command<void>('map_camera', { sceneId, camera: next, send }))
      .catch((error: unknown) => setError(errorMessage(error)))
  }

  function setCamera(next: Camera, commit: 'immediate' | 'delayed' | 'no') {
    camera.current = next
    setView((previous) => (previous ? { ...previous, camera: next } : previous))
    if (commit === 'immediate') persist(next, follow)
    if (commit === 'delayed') {
      window.clearTimeout(timer.current)
      timer.current = window.setTimeout(() => persist(next, follow), 150)
    }
  }

  async function edit(request: Edit) {
    setBusy(true)
    setError('')
    try {
      try {
        await command('map_fog', { sceneId, edit: request })
      } catch (error) {
        if (request.action !== 'add' || !needsConfirmation(error)) throw error
        if (!window.confirm(errorMessage(error))) return
        await command('map_fog', {
          sceneId,
          edit: { ...request, confirmed: true },
        })
      }
      const state = await command<PrivateView>('map_view', { sceneId })
      setView({ ...state, camera: camera.current ?? state.camera })
    } catch (error) {
      setError(errorMessage(error))
    } finally {
      setBusy(false)
      clear()
    }
  }

  useEffect(() => {
    let current = true
    void command<Layers>('map_tokens', { sceneId })
      .then((layer) => {
        if (current) setLayers(layer)
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [sceneId])

  async function editToken(edit: Record<string, unknown>) {
    setError('')
    setBusy(true)
    try {
      setLayers(await command<Layers>('edit_map_token', { sceneId, edit }))
    } catch (cause) {
      setError(errorMessage(cause))
      setLayers(
        await command<Layers>('map_tokens', { sceneId }).catch(() => layers),
      )
    } finally {
      setBusy(false)
    }
  }

  function clear() {
    measuring.current = null
    moving.current = null
    setMeasurement(undefined)
    drawing.current = undefined
    pan.current = undefined
    setDraft(undefined)
  }

  function updateDraft(item: Stroke) {
    drawing.current = item
    setDraft(item)
  }

  if (!view || !image)
    return <p role="status">{error || 'Chargement de la carte…'}</p>
  const bounded = ([x, y]: Point): Point => [
    Math.max(0, Math.min(view.width, x)),
    Math.max(0, Math.min(view.height, y)),
  ]

  return (
    <div className="map-workspace">
      <div className="studio-actions map-tools">
        <label>
          Outil{' '}
          <select
            value={tool}
            onChange={(event) => {
              clear()
              setTool(event.target.value as Tool)
            }}
          >
            <option value="pan">Déplacer</option>
            <option value="brush">Pinceau</option>
            <option value="rectangle">Rectangle</option>
            <option value="polygon">Polygone</option>
            <option value="measure" disabled={!view.grid}>
              Mesurer
            </option>
            <option value="tokens">Placer ou déplacer un jeton</option>
          </select>
        </label>
        <label>
          Masque{' '}
          <select
            value={mode}
            onChange={(event) => {
              clear()
              setMode(event.target.value as Stroke['mode'])
            }}
          >
            <option value="reveal">Révéler</option>
            <option value="hide">Masquer</option>
          </select>
        </label>
        {tool === 'brush' && (
          <label>
            Rayon{' '}
            <input
              type="range"
              min="2"
              max="200"
              value={radius}
              onChange={(event) => setRadius(Number(event.target.value))}
            />
          </label>
        )}
        <label>
          Opacité MJ{' '}
          <input
            type="range"
            min="0.1"
            max="1"
            step="0.05"
            value={opacity}
            onChange={(event) => {
              const value = Number(event.target.value)
              setOpacity(value)
              if (!savePreferences({ fogOpacity: value }))
                setError('Impossible d’enregistrer l’opacité.')
            }}
          />
        </label>
        <Control
          onClick={() =>
            setCamera(
              {
                centerX: view.width / 2,
                centerY: view.height / 2,
                zoom: 1,
                rotationDeg: 0,
              },
              'immediate',
            )
          }
        >
          Ajuster
        </Control>
        <Control
          onClick={() =>
            setCamera(
              {
                ...view.camera,
                rotationDeg: ((view.camera.rotationDeg + 195) % 360) - 180,
              },
              'immediate',
            )
          }
        >
          Tourner 15°
        </Control>
        <label>
          <input
            type="checkbox"
            checked={follow}
            onChange={(event) => {
              setFollow(event.target.checked)
              persist(camera.current ?? view.camera, event.target.checked)
            }}
          />{' '}
          Suivi joueurs
        </label>
        <Control onClick={() => persist(view.camera, true)}>
          Envoyer la caméra
        </Control>
        <Control
          disabled={busy || view.cursor === 0}
          onClick={() => void edit({ action: 'undo' })}
        >
          Annuler le trait
        </Control>
        <Control
          disabled={busy || view.cursor === view.count}
          onClick={() => void edit({ action: 'redo' })}
        >
          Rétablir
        </Control>
        {tool === 'polygon' && (
          <Control
            disabled={busy || (draft?.points.length ?? 0) < 3}
            onClick={() => {
              if (drawing.current)
                void edit({
                  action: 'add',
                  stroke: drawing.current,
                  confirmed: false,
                })
            }}
          >
            Terminer le polygone
          </Control>
        )}
        {(['reveal', 'hide'] as const).map((value) => (
          <Control
            key={value}
            disabled={busy}
            onClick={() =>
              void edit({
                action: 'add',
                stroke: { mode: value, shape: 'all', points: [], radius: null },
                confirmed: false,
              })
            }
          >
            {value === 'reveal' ? 'Tout révéler' : 'Tout masquer'}
          </Control>
        ))}
      </div>
      <GridEditor
        grid={view.grid}
        save={(grid) => {
          void command<PrivateView>('map_grid', { sceneId, grid })
            .then((next) => {
              if (!grid && tool === 'measure') setTool('pan')
              setView({ ...next, camera: camera.current ?? next.camera })
            })
            .catch((cause: unknown) => setError(errorMessage(cause)))
        }}
      />
      <TokenEditor
        layer={layers}
        selected={selected}
        select={setSelected}
        point={point ?? [view.width / 2, view.height / 2]}
        size={view}
        edit={(edit) => {
          if (!busy) void editToken(edit)
        }}
        snap={snap}
        toggleSnap={setSnap}
      />
      {measurement && view.grid && (
        <output aria-label="Distance">
          {gridDistance(...measurement, view.grid).toLocaleString('fr-FR', {
            maximumFractionDigits: 2,
          })}{' '}
          m
        </output>
      )}
      <MapRenderer
        view={view}
        image={image}
        privateView
        opacity={opacity}
        draft={draft}
        measurement={measurement}
        layers={layers}
        selected={selected}
        onZoom={(factor, screen, size) => {
          if (!drawing.current) {
            const current = camera.current ?? view.camera
            setCamera(
              zoomAt(current, current.zoom * factor, screen, view, size),
              'delayed',
            )
          }
        }}
        onCancel={clear}
        onGesture={(type, position, screen, size) => {
          if (type === 'cancel') {
            clear()
            return
          }
          if (busy) return
          const point = bounded(position)
          if (tool === 'measure') {
            if (type === 'down') measuring.current = point
            if (measuring.current) setMeasurement([measuring.current, point])
            if (type === 'up') measuring.current = null
            return
          }
          if (tool === 'tokens') {
            if (type === 'down') {
              const selected = [...layers.tokens].reverse().find((token) => {
                const angle = (-token.rotationDeg * Math.PI) / 180
                const dx = point[0] - token.x
                const dy = point[1] - token.y
                return (
                  Math.abs(Math.cos(angle) * dx - Math.sin(angle) * dy) <=
                    token.width / 2 &&
                  Math.abs(Math.sin(angle) * dx + Math.cos(angle) * dy) <=
                    token.height / 2
                )
              })
              setSelected(selected?.id)
              setPoint(point)
              if (selected && !selected.locked)
                moving.current = {
                  id: selected.id,
                  offset: [selected.x - point[0], selected.y - point[1]],
                }
            } else if (type === 'up' && moving.current) {
              const { id, offset } = moving.current
              moving.current = null
              const [x, y] = bounded([
                point[0] + offset[0],
                point[1] + offset[1],
              ])
              const previous = layers.tokens.find((token) => token.id === id)
              if (previous && (previous.x !== x || previous.y !== y))
                void editToken({ kind: 'move', id, x, y, snap })
            }
            return
          }
          if (tool === 'pan') {
            if (type === 'down')
              pan.current = {
                from: screen,
                camera: camera.current ?? view.camera,
              }
            else if (pan.current) {
              const origin = pan.current
              const conversion = transform(origin.camera, view, size)
              const [sx, sy] = conversion.toMap(origin.from)
              const [x, y] = conversion.toMap(screen)
              setCamera(
                clampCamera(
                  {
                    ...origin.camera,
                    centerX: origin.camera.centerX + sx - x,
                    centerY: origin.camera.centerY + sy - y,
                  },
                  view,
                ),
                type === 'up' ? 'immediate' : 'no',
              )
              if (type === 'up') pan.current = undefined
            }
            return
          }
          if (tool === 'polygon') {
            if (type === 'down')
              updateDraft({
                mode,
                shape: 'polygon',
                points: [...(drawing.current?.points ?? []), point].slice(
                  0,
                  4096,
                ),
                radius: null,
              })
            return
          }
          if (type === 'down') {
            updateDraft({
              mode,
              shape: tool,
              points: [point],
              radius: tool === 'brush' ? radius : null,
            })
            return
          }
          const item = drawing.current
          if (!item) return
          const points =
            tool === 'rectangle'
              ? [item.points[0], point]
              : [...item.points.slice(0, 4095), point]
          const next = { ...item, points }
          if (type === 'up') {
            if (
              tool === 'rectangle' &&
              (points[0][0] === point[0] || points[0][1] === point[1])
            ) {
              clear()
              return
            }
            void edit({ action: 'add', stroke: next, confirmed: false })
          } else updateDraft(next)
        }}
      />
      {error && <p role="alert">{error}</p>}
    </div>
  )
}
