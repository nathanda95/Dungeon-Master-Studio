import { get } from './elements'
import { RevealState, type Reveal } from './reveal-state'

const overlay = get('reveals')
const blackout = get('blackout')
const terrain = get('terrain')
const report = get('reveal-report')
const model = new RevealState()
let eventId = 0
let zoom = false
const items = Array.from({ length: 10 }, (_, id): Reveal => ({
  id,
  x: ((id % 5) + 0.5) / 5,
  y: id < 5 ? 0.28 : 0.72,
  rotation: ((id % 3) - 1) * 13,
  width: 0.25,
}))

const images = items.map(({ id }) => {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 256
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#242a31'
  ctx.fillRect(0, 0, 256, 256)
  ctx.strokeStyle = '#c5a46d'
  ctx.lineWidth = 8
  ctx.strokeRect(12, 12, 232, 232)
  ctx.fillStyle = `hsl(${35 + id * 20}, 55%, 58%)`
  ctx.beginPath()
  ctx.arc(128, 128, 55 + id * 2, 0, 2 * Math.PI)
  ctx.fill()
  return canvas.toDataURL('image/png')
})

function render(animate: boolean) {
  overlay.replaceChildren(
    ...model.items.map((item) => {
      const img = new Image()
      img.src = images[item.id]
      img.alt = `Révélation synthétique ${item.id + 1}`
      img.style.left = `${item.x * 100}%`
      img.style.top = `${item.y * 100}%`
      img.style.width = `${item.width * 100}cqmin`
      const settled = `translate(-50%, -50%) rotate(${item.rotation}deg)`
      img.style.transform = settled
      if (
        animate &&
        blackout.hidden &&
        !matchMedia('(prefers-reduced-motion: reduce)').matches
      ) {
        img.animate(
          [
            { transform: 'translate(-50%, -240%) rotate(-24deg)' },
            {
              transform: `translate(-50%, -44%) rotate(${item.rotation + 4}deg)`,
              offset: 0.78,
            },
            { transform: settled },
          ],
          {
            duration: 800,
            delay: item.id * 12,
            easing: 'cubic-bezier(.15,.55,.3,1)',
          },
        )
      }
      return img
    }),
  )
  report.textContent = `${model.items.length} images · ${animate && blackout.hidden ? 'événement' : 'état stable'}`
}

function reveal() {
  if (!blackout.hidden) return
  if (model.apply(++eventId, items)) render(true)
}
function repeat() {
  if (!eventId || !blackout.hidden) return
  if (model.apply(eventId, items)) render(true)
  else report.textContent = 'Événement dupliqué ignoré.'
}
function restore() {
  model.snapshot(items)
  render(false)
}
function moveCamera() {
  zoom = !zoom
  terrain.style.transform = zoom ? 'scale(1.7) translate(12%, 4%)' : ''
}
function black() {
  blackout.hidden = false
  overlay
    .getAnimations({ subtree: true })
    .forEach((animation) => animation.cancel())
}
function unblack() {
  blackout.hidden = true
}
const actions = { reveal, repeat, restore, zoom: moveCamera, black, unblack }
type Action = keyof typeof actions

if (document.body.classList.contains('projection-window')) {
  if (isTauri()) {
    void listen<Action>('dms008-lab', ({ payload }) => {
      if (Object.hasOwn(actions, payload)) actions[payload]()
    }).catch(console.error)
  }
} else {
  for (const action of Object.keys(actions) as Action[]) {
    get(action).addEventListener('click', () => {
      actions[action]()
      if (isTauri()) void invoke('lab_reveal', { action }).catch(console.error)
    })
  }
  get('frames').addEventListener('click', () => void measure())
  if (isTauri()) {
    const select = get<HTMLSelectElement>('lab-screen')
    const status = get('lab-window-report')
    get('native-reveal').hidden = false
    void invoke<[{ key: string; title: string }[], boolean]>('player_screens')
      .then(([screens]) =>
        select.append(
          ...screens.map(({ title, key }) => new Option(title, key)),
        ),
      )
      .catch((error: unknown) => {
        status.textContent = String(error)
      })
    const native = async (command: string, args?: Record<string, unknown>) => {
      try {
        await invoke(command, args)
        status.textContent = ''
      } catch (error) {
        status.textContent =
          typeof error === 'object' && error && 'message' in error
            ? String(error.message)
            : String(error)
      }
    }
    get('lab-open').addEventListener('click', () => {
      if (select.value) void native('open_player', { target: select.value })
      else status.textContent = 'Choisissez un écran cible.'
    })
    get('lab-close').addEventListener(
      'click',
      () => void native('close_player'),
    )
  }
}

async function measure() {
  if (!blackout.hidden) return
  if (model.apply(++eventId, items)) render(true)
  const intervals: number[] = []
  let previous = await new Promise<number>((resolve) =>
    requestAnimationFrame(resolve),
  )
  for (let frame = 0; frame < 60; frame++) {
    const time = await new Promise<number>((resolve) =>
      requestAnimationFrame(resolve),
    )
    intervals.push(time - previous)
    previous = time
  }
  intervals.sort((a, b) => a - b)
  report.textContent = `60 intervalles rAF · p50 ${intervals[29].toFixed(2)} ms · p95 ${intervals[56].toFixed(2)} ms`
}
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
