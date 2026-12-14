import { transform, type MapView, type Size, type Stroke } from './map-geometry'

function stroke(ctx: CanvasRenderingContext2D, item: Stroke, size: Size) {
  ctx.globalCompositeOperation =
    item.mode === 'reveal' ? 'destination-out' : 'source-over'
  ctx.fillStyle = '#000'
  ctx.strokeStyle = '#000'
  const [first, ...rest] = item.points
  if (item.shape === 'all') {
    ctx.fillRect(0, 0, size.width, size.height)
    return
  }
  if (!first) return
  ctx.beginPath()
  if (item.shape === 'rectangle' && rest[0]) {
    ctx.rect(first[0], first[1], rest[0][0] - first[0], rest[0][1] - first[1])
  } else if (item.shape === 'brush' && !rest.length) {
    ctx.arc(first[0], first[1], item.radius ?? 1, 0, Math.PI * 2)
  } else {
    ctx.moveTo(...first)
    for (const point of rest) ctx.lineTo(...point)
    if (item.shape === 'brush') {
      ctx.lineWidth = 2 * (item.radius ?? 1)
      ctx.lineCap = 'round'
      ctx.lineJoin = 'round'
      ctx.stroke()
      return
    }
    ctx.closePath()
  }
  ctx.fill()
}

export function renderFog(view: MapView, viewport: Size, draft?: Stroke) {
  const canvas = document.createElement('canvas')
  canvas.width = viewport.width
  canvas.height = viewport.height
  const ctx = canvas.getContext('2d', { willReadFrequently: true })
  if (!ctx) throw Error('Masque indisponible.')
  const { angle, scale } = transform(view.camera, view, viewport)
  ctx.fillStyle = '#000'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  ctx.save()
  ctx.translate(viewport.width / 2, viewport.height / 2)
  ctx.rotate(angle)
  ctx.scale(scale, scale)
  ctx.translate(-view.camera.centerX, -view.camera.centerY)
  ctx.beginPath()
  ctx.rect(0, 0, view.width, view.height)
  ctx.clip()
  if (view.fogBase === 'visible') ctx.clearRect(0, 0, view.width, view.height)
  for (const item of view.fogOps) stroke(ctx, item, view)
  if (draft) stroke(ctx, draft, view)
  ctx.restore()
  // Pixels only partly cut by anti-aliasing are still unexplored.
  const pixels = ctx.getImageData(0, 0, canvas.width, canvas.height)
  for (let index = 3; index < pixels.data.length; index += 4) {
    if (pixels.data[index] > 0) pixels.data[index] = 255
  }
  ctx.putImageData(pixels, 0, 0)
  return canvas
}
