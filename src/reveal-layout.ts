export type Placement = { x: number; y: number; size: number; rotation: number }
export type RevealAnimation = 'drop' | 'instant' | 'fade'
export type RevealStyle = 'raw' | 'shadow' | 'frame'
export type PublicReveal = Placement & {
  id: string
  name: string | null
  description: string | null
  depth: number
  style: RevealStyle
}
export type Entrance = { id: string; animation: RevealAnimation }

const limit = (value: number, min: number, max: number) =>
  Math.min(max, Math.max(min, value))

export function moveReveal(
  start: Placement,
  mode: 'move' | 'resize' | 'rotate',
  deltaX: number,
  deltaY: number,
  bounds: { width: number; height: number },
): Placement {
  if (bounds.width <= 0 || bounds.height <= 0) return start
  if (mode === 'move') {
    return {
      ...start,
      x: limit(start.x + deltaX / bounds.width, 0, 1),
      y: limit(start.y + deltaY / bounds.height, 0, 1),
    }
  }
  if (mode === 'resize') {
    return {
      ...start,
      size: limit(
        start.size + (deltaX * 2) / Math.min(bounds.width, bounds.height),
        0.05,
        1.5,
      ),
    }
  }
  return {
    ...start,
    rotation:
      ((((start.rotation + deltaX * 0.7 + 540) % 360) + 360) % 360) - 180,
  }
}

export function revealStyle(position: Placement, depth: number) {
  return {
    left: position.x * 100 + '%',
    top: position.y * 100 + '%',
    width: position.size * 100 + 'cqmin',
    transform: 'translate(-50%, -50%) rotate(' + position.rotation + 'deg)',
    zIndex: depth + 500,
  }
}

export async function playRevealSequence(
  length: number,
  interval: number,
  signal: AbortSignal,
  publish: (index: number) => Promise<void>,
  wait = (ms: number, signal: AbortSignal) =>
    new Promise<void>((resolve) => {
      if (signal.aborted) {
        resolve()
        return
      }
      const stop = () => {
        window.clearTimeout(timer)
        signal.removeEventListener('abort', stop)
        resolve()
      }
      const timer = window.setTimeout(stop, ms)
      signal.addEventListener('abort', stop, { once: true })
    }),
) {
  for (let index = 0; index < length; index++) {
    if (signal.aborted) return
    if (index && interval > 0) await wait(interval, signal)
    if (signal.aborted) return
    await publish(index)
  }
}
