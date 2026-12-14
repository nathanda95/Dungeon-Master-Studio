import type { Token } from './MapLayers'

export type Point = [number, number]
export type Size = { width: number; height: number }
export type Camera = {
  centerX: number
  centerY: number
  zoom: number
  rotationDeg: number
}
export type Stroke = {
  mode: 'hide' | 'reveal'
  shape: 'brush' | 'rectangle' | 'polygon' | 'all'
  points: Point[]
  radius: number | null
}
export type MapView = Size & {
  camera: Camera
  fogOps: Stroke[]
  fogEnabled: boolean
  fogBase?: 'hidden' | 'visible'
  grid?: PublicGrid | null
  tokens?: Token[]
}

export function transform(camera: Camera, map: Size, viewport: Size) {
  const scale =
    Math.min(viewport.width / map.width, viewport.height / map.height) *
    camera.zoom
  const angle = (camera.rotationDeg * Math.PI) / 180
  const sin = Math.sin(angle)
  const cos = Math.cos(angle)
  const toMap = ([x, y]: Point): Point => {
    const dx = (x - viewport.width / 2) / scale
    const dy = (y - viewport.height / 2) / scale
    return [
      camera.centerX + cos * dx + sin * dy,
      camera.centerY - sin * dx + cos * dy,
    ]
  }
  const toScreen = ([x, y]: Point): Point => {
    const dx = x - camera.centerX
    const dy = y - camera.centerY
    return [
      viewport.width / 2 + scale * (cos * dx - sin * dy),
      viewport.height / 2 + scale * (sin * dx + cos * dy),
    ]
  }
  return { scale, angle, toMap, toScreen }
}

export function zoomAt(
  camera: Camera,
  zoom: number,
  anchor: Point,
  map: Size,
  viewport: Size,
): Camera {
  const next = { ...camera, zoom: Math.min(16, Math.max(0.125, zoom)) }
  const before = transform(camera, map, viewport).toMap(anchor)
  const after = transform(next, map, viewport).toMap(anchor)
  return clampCamera(
    {
      ...next,
      centerX: next.centerX + before[0] - after[0],
      centerY: next.centerY + before[1] - after[1],
    },
    map,
  )
}

export function clampCamera(camera: Camera, map: Size): Camera {
  return {
    ...camera,
    centerX: Math.max(0, Math.min(map.width, camera.centerX)),
    centerY: Math.max(0, Math.min(map.height, camera.centerY)),
  }
}

export type PublicGrid = { sizePx: number; offsetX: number; offsetY: number }
export type Grid = PublicGrid & {
  meters: number
  showGm: boolean
  showPlayer: boolean
}

export function gridDistance(from: Point, to: Point, grid: Grid) {
  return (
    (Math.hypot(to[0] - from[0], to[1] - from[1]) * grid.meters) / grid.sizePx
  )
}
