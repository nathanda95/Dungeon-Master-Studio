import { get } from './elements'

type Point = { x: number; y: number }
type Stroke = { points: Point[]; reveal: boolean; diameter: number }
const canvas = get<HTMLCanvasElement>('fog')
const base = get<HTMLCanvasElement>('source')
const area = get('map')
const report = get('map-report')
const mode = get<HTMLSelectElement>('mode')
const strokes: Stroke[] = []
let cursor = 0
let drawing: Stroke | undefined

function context(target: HTMLCanvasElement) {
  const result = target.getContext('2d')
  if (!result) throw new Error('Canvas 2D indisponible.')
  return result
}

function paint(stroke: Stroke, points = stroke.points, ctx = context(canvas)) {
  const [first, ...rest] = points
  if (!first) return
  ctx.globalCompositeOperation = stroke.reveal
    ? 'destination-out'
    : 'source-over'
  ctx.fillStyle = '#000'
  ctx.strokeStyle = '#000'
  ctx.lineWidth = stroke.diameter
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  ctx.beginPath()
  if (!rest.length) {
    ctx.arc(first.x, first.y, stroke.diameter / 2, 0, 2 * Math.PI)
    ctx.fill()
  } else {
    ctx.moveTo(first.x, first.y)
    rest.forEach(({ x, y }) => ctx.lineTo(x, y))
    ctx.stroke()
  }
}

function reconstructTiles(size: number) {
  const tileSize = 512
  const last = Math.ceil(size / tileSize) - 1
  const tiles = new Map<string, CanvasRenderingContext2D>()
  for (const stroke of strokes.slice(0, cursor)) {
    const r = stroke.diameter / 2
    const xs = stroke.points.map(({ x }) => x)
    const ys = stroke.points.map(({ y }) => y)
    const index = (value: number) =>
      Math.max(0, Math.min(last, Math.floor(value / tileSize)))
    for (
      let y = index(Math.min(...ys) - r);
      y <= index(Math.max(...ys) + r);
      y++
    ) {
      for (
        let x = index(Math.min(...xs) - r);
        x <= index(Math.max(...xs) + r);
        x++
      ) {
        const key = `${x},${y}`
        let ctx = tiles.get(key)
        if (!ctx) {
          if (!stroke.reveal) continue
          const tile = document.createElement('canvas')
          tile.width = tile.height = tileSize
          ctx = context(tile)
          ctx.fillStyle = '#000'
          ctx.fillRect(0, 0, tileSize, tileSize)
          ctx.translate(-x * tileSize, -y * tileSize)
          tiles.set(key, ctx)
        }
        paint(stroke, stroke.points, ctx)
      }
    }
  }
  return {
    count: tiles.size,
    alpha(x: number, y: number) {
      const tile = tiles.get(
        `${Math.floor(x / tileSize)},${Math.floor(y / tileSize)}`,
      )
      return tile?.getImageData(x % tileSize, y % tileSize, 1, 1).data[3] ?? 255
    },
    dispose() {
      for (const ctx of tiles.values()) ctx.canvas.width = 0
    },
  }
}

function rebuild(size = canvas.width) {
  const ctx = context(canvas)
  ctx.globalCompositeOperation = 'source-over'
  ctx.fillStyle = '#000'
  ctx.fillRect(0, 0, size, size)
  for (let index = 0; index < cursor; index++) paint(strokes[index])
}

function reset(size: number) {
  base.width = base.height = canvas.width = canvas.height = size
  strokes.length = 0
  cursor = 0
  drawing = undefined
  const ctx = context(base)
  ctx.fillStyle = '#435248'
  ctx.fillRect(0, 0, size, size)
  ctx.fillStyle = '#b39157'
  ctx.fillRect(size / 4, size / 4, size / 2, size / 2)
  rebuild()
}

function point(event: PointerEvent) {
  const rect = area.getBoundingClientRect()
  return {
    x: ((event.clientX - rect.left) * canvas.width) / rect.width,
    y: ((event.clientY - rect.top) * canvas.height) / rect.height,
  }
}
area.addEventListener('pointerdown', (event) => {
  if (!event.isPrimary || event.button !== 0) return
  area.setPointerCapture(event.pointerId)
  drawing = {
    points: [point(event)],
    reveal: mode.value === 'reveal',
    diameter: canvas.width / 16,
  }
  paint(drawing)
})
area.addEventListener('pointermove', (event) => {
  if (!event.isPrimary || !drawing) return
  const next = point(event)
  paint(drawing, [drawing.points.at(-1)!, next])
  drawing.points.push(next)
})
area.addEventListener('pointerup', (event) => {
  if (!event.isPrimary || !drawing) return
  const end = point(event)
  paint(drawing, [drawing.points.at(-1)!, end])
  drawing.points.push(end)
  strokes.splice(cursor, strokes.length - cursor, drawing)
  cursor++
  drawing = undefined
})
area.addEventListener('lostpointercapture', () => {
  if (drawing) {
    drawing = undefined
    rebuild()
  }
})
get('undo').addEventListener('click', () => {
  cursor = Math.max(0, cursor - 1)
  rebuild()
})
get('redo').addEventListener('click', () => {
  cursor = Math.min(strokes.length, cursor + 1)
  rebuild()
})
get<HTMLSelectElement>('size').addEventListener('change', (event) =>
  reset(Number((event.currentTarget as HTMLSelectElement).value)),
)

get('profile').addEventListener('click', async () => {
  const lines: string[] = []
  for (const size of [1024, 4096, 8192]) {
    reset(size)
    const original = context(base)
      .getImageData(size / 2, size / 2, 1, 1)
      .data.join(',')
    strokes.push(
      {
        reveal: true,
        diameter: size / 8,
        points: [
          { x: size / 4, y: size / 2 },
          { x: (3 * size) / 4, y: size / 2 },
        ],
      },
      {
        reveal: false,
        diameter: size / 16,
        points: [{ x: size / 2, y: size / 2 }],
      },
    )
    const alpha = (x: number, y: number) =>
      context(canvas).getImageData(x, y, 1, 1).data[3]
    const times: number[] = []
    for (let index = 0; index < 7; index++) {
      cursor = 2
      const start = performance.now()
      rebuild()
      const hidden = alpha(size / 2, size / 2)
      times.push(performance.now() - start)
      if (
        hidden !== 255 ||
        alpha(0, 0) !== 255 ||
        alpha(size / 3, size / 2) !== 0
      )
        throw new Error('Assert pixels reveal/hide.')
      cursor = 1
      rebuild()
      if (
        alpha(size / 2, size / 2) !== 0 ||
        context(base)
          .getImageData(size / 2, size / 2, 1, 1)
          .data.join(',') !== original
      )
        throw new Error('Assert undo et carte originale.')
      await new Promise<void>((resolve) =>
        requestAnimationFrame(() => resolve()),
      )
    }
    times.sort((a, b) => a - b)
    lines.push(
      `${size}² · pixels OK · médiane ${times[3].toFixed(2)} ms · deux tampons RGBA ${(size * size * 8) / 2 ** 20} Mio (théoriques)`,
    )
    if (size === 8192) {
      const tiledTimes: number[] = []
      cursor = 2
      rebuild()
      let tileCount = 0
      for (let index = 0; index < 7; index++) {
        const start = performance.now()
        const tiles = reconstructTiles(size)
        const center = tiles.alpha(size / 2, size / 2)
        tiledTimes.push(performance.now() - start)
        tileCount = tiles.count
        if (center !== 255) throw new Error('Assert masquage tuilé.')
        for (const [x, y] of [
          [0, 0],
          [3072, 4095],
          [3072, 4096],
          [4096, 4096],
        ]) {
          if (tiles.alpha(x, y) !== alpha(x, y))
            throw new Error('Assert couture de tuiles.')
        }
        tiles.dispose()
        await new Promise<void>((resolve) =>
          requestAnimationFrame(() => resolve()),
        )
      }
      tiledTimes.sort((a, b) => a - b)
      lines.push(
        `8192² · tuiles 512² · coutures OK · médiane ${tiledTimes[3].toFixed(2)} ms · ${tileCount} Mio de masque RGBA (théoriques)`,
      )
    }
    report.textContent = lines.join('\n')
  }
  get<HTMLSelectElement>('size').value = '8192'
})
reset(1024)
