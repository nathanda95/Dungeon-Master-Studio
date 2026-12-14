import { renderFog } from './fog-render'
import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type PointerEvent,
  type ReactNode,
} from 'react'
import 'konva/lib/shapes/Image'
import 'konva/lib/shapes/Text'
import 'konva/lib/shapes/Ellipse'
import type { Layers, Token } from './MapLayers'
import { invoke } from '@tauri-apps/api/core'
import {
  Ellipse,
  Group,
  Text,
  Image as KImage,
  Layer,
  Shape,
  Stage,
} from 'react-konva/lib/ReactKonvaCore'
import {
  transform,
  type MapView,
  type Grid,
  type Point,
  type Size,
  type Stroke,
} from './map-geometry'

type Props = {
  view: MapView
  image: HTMLImageElement
  privateView?: boolean
  opacity?: number
  draft?: Stroke
  measurement?: [Point, Point]
  layers?: Layers
  frame?: string
  selected?: string
  onGesture?: (
    type: 'down' | 'move' | 'up' | 'cancel',
    map: Point,
    screen: Point,
    viewport: Size,
    event: PointerEvent<HTMLDivElement>,
  ) => void
  onZoom?: (factor: number, screen: Point, viewport: Size) => void
  onCancel?: () => void
  children?: ReactNode
}

function TokenGraphic({
  token,
  frame,
  selected,
}: {
  token: Token
  frame?: string
  selected: boolean
}) {
  const [image, setImage] = useState<HTMLImageElement>()
  const asset = token.imageAssetId
  const hasPublicImage = token.hasImage
  const id = token.id
  useEffect(() => {
    if (!asset && !(frame && hasPublicImage)) return
    let cancelled = false
    let url = ''
    const input = frame
      ? invoke<ArrayBuffer>('projection_token_image', { frame, tokenId: id })
      : invoke<ArrayBuffer>('preview_asset', { id: asset })
    void input
      .then(async (bytes) => {
        if (cancelled) return
        url = URL.createObjectURL(new Blob([bytes]))
        const next = new Image()
        next.src = url
        await next.decode()
        if (!cancelled) setImage(next)
      })
      .catch(() => undefined)
    return () => {
      cancelled = true
      if (url) URL.revokeObjectURL(url)
    }
  }, [asset, frame, hasPublicImage, id])
  return (
    <Group x={token.x} y={token.y} rotation={token.rotationDeg}>
      <Ellipse
        radiusX={token.width / 2}
        radiusY={token.height / 2}
        fill="#343b47"
        stroke={selected ? '#e4ba76' : '#c5a46d'}
        strokeWidth={selected ? 3 : 1}
      />
      {image && (
        <KImage
          image={image}
          x={-token.width / 2}
          y={-token.height / 2}
          width={token.width}
          height={token.height}
        />
      )}
      <Text
        text={token.marker ? token.name + ' · ' + token.marker : token.name}
        y={token.height / 2 + 2}
        x={-token.width}
        width={token.width * 2}
        align="center"
        fontSize={Math.max(7, Math.min(20, token.width / 3))}
        fill="#fff"
        shadowColor="#000"
        shadowBlur={3}
      />
    </Group>
  )
}

export function MapRenderer({
  view,
  image,
  privateView,
  opacity = 0.65,
  draft,
  measurement,
  layers,
  frame,
  selected,
  onGesture,
  onZoom,
  onCancel,
  children,
}: Props) {
  const host = useRef<HTMLDivElement>(null)
  const [viewport, setViewport] = useState<Size>({ width: 0, height: 0 })
  const gestureActive = useRef(false)
  useLayoutEffect(() => {
    const node = host.current
    if (!node) return
    const observer = new ResizeObserver(([entry]) => {
      setViewport({
        width: Math.floor(entry.contentRect.width),
        height: Math.floor(entry.contentRect.height),
      })
    })
    observer.observe(node)
    return () => observer.disconnect()
  }, [])
  const enough =
    viewport.width > 0 &&
    viewport.height > 0 &&
    image.naturalWidth === view.width &&
    image.naturalHeight === view.height
  const needsFog = view.fogEnabled || Boolean(draft)
  const mask = useMemo(() => {
    if (!enough || !needsFog) return undefined
    try {
      return renderFog(view, viewport, draft)
    } catch {
      return undefined
    }
  }, [needsFog, enough, view, viewport, draft])
  const coordinates = transform(view.camera, view, viewport)
  const grid =
    privateView && !(view.grid as Grid | null | undefined)?.showGm
      ? undefined
      : view.grid
  const available = enough && (!needsFog || Boolean(mask))

  function gesture(
    type: 'down' | 'move' | 'up' | 'cancel',
    event: PointerEvent<HTMLDivElement>,
  ) {
    if (!onGesture || !event.isPrimary || !enough) return
    if (type === 'down' && event.button !== 0) return
    if (type !== 'down' && !gestureActive.current) return
    if (type === 'down') {
      gestureActive.current = true
      event.currentTarget.focus()
      event.currentTarget.setPointerCapture(event.pointerId)
    }
    if (type === 'up' || type === 'cancel') gestureActive.current = false
    const rect = event.currentTarget.getBoundingClientRect()
    const screen: Point = [event.clientX - rect.left, event.clientY - rect.top]
    onGesture(type, coordinates.toMap(screen), screen, viewport, event)
  }

  return (
    <div
      className="map-renderer"
      ref={host}
      aria-label={privateView ? 'Carte MJ' : 'Carte joueurs'}
    >
      {available && (
        <Stage
          width={viewport.width}
          height={viewport.height}
          listening={false}
        >
          <Layer>
            <Group
              x={viewport.width / 2}
              y={viewport.height / 2}
              scaleX={coordinates.scale}
              scaleY={coordinates.scale}
              offsetX={view.camera.centerX}
              offsetY={view.camera.centerY}
              rotation={view.camera.rotationDeg}
            >
              <KImage image={image} width={view.width} height={view.height} />
              {grid && coordinates.scale * grid.sizePx >= 3 && (
                <Shape
                  sceneFunc={(context) => {
                    const first = (offset: number) =>
                      ((offset % grid.sizePx) + grid.sizePx) % grid.sizePx
                    context.save()
                    context.beginPath()
                    context.rect(0, 0, view.width, view.height)
                    context.clip()
                    context.beginPath()
                    for (
                      let x = first(grid.offsetX);
                      x < view.width;
                      x += grid.sizePx
                    ) {
                      context.moveTo(x, 0)
                      context.lineTo(x, view.height)
                    }
                    for (
                      let y = first(grid.offsetY);
                      y < view.height;
                      y += grid.sizePx
                    ) {
                      context.moveTo(0, y)
                      context.lineTo(view.width, y)
                    }
                    context.setAttr('strokeStyle', 'rgba(255,255,255,.55)')
                    context.setAttr('lineWidth', 1 / coordinates.scale)
                    context.stroke()
                    context.restore()
                  }}
                />
              )}
              {(layers?.tokens ?? view.tokens ?? []).map((token) => (
                <TokenGraphic
                  key={
                    token.id +
                    (token.imageAssetId ?? '') +
                    (token.imageRevision ?? '')
                  }
                  token={token}
                  frame={frame}
                  selected={selected === token.id}
                />
              ))}
            </Group>
            {mask && (
              <KImage image={mask} opacity={privateView ? opacity : 1} />
            )}
            {privateView &&
              layers?.annotations.map((note) => {
                const [x, y] = coordinates.toScreen([note.x, note.y])
                return (
                  <Text
                    key={note.id}
                    x={x}
                    y={y}
                    text={'◆ ' + note.text}
                    width={240}
                    fill="#f3d691"
                    shadowColor="#000"
                    shadowBlur={4}
                    fontSize={14}
                  />
                )
              })}
            {privateView && measurement && (
              <Shape
                sceneFunc={(context) => {
                  const [from, to] = measurement.map(coordinates.toScreen)
                  context.beginPath()
                  context.moveTo(...from)
                  context.lineTo(...to)
                  context.setAttr('strokeStyle', '#e4ba76')
                  context.setAttr('lineWidth', 2)
                  context.stroke()
                }}
              />
            )}
          </Layer>
        </Stage>
      )}
      {onGesture && (
        <div
          className="map-interaction"
          tabIndex={0}
          aria-label="Outils de la carte"
          onPointerDown={(event) => gesture('down', event)}
          onPointerMove={(event) => gesture('move', event)}
          onPointerUp={(event) => gesture('up', event)}
          onPointerCancel={(event) => gesture('cancel', event)}
          onLostPointerCapture={(event) => gesture('cancel', event)}
          onKeyDown={(event) => {
            if (event.key === 'Escape') {
              gestureActive.current = false
              onCancel?.()
            }
          }}
          onWheel={(event) => {
            const rect = event.currentTarget.getBoundingClientRect()
            onZoom?.(
              event.deltaY < 0 ? 1.15 : 1 / 1.15,
              [event.clientX - rect.left, event.clientY - rect.top],
              viewport,
            )
          }}
        />
      )}
      {children}
    </div>
  )
}
