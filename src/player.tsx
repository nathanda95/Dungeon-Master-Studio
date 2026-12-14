import './reveal.css'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { flushSync } from 'react-dom'
import { createRoot } from 'react-dom/client'
import { MapRenderer } from './MapRenderer'
import { RevealPlayer } from './reveal-player'
import { ProjectionSync, type Snapshot } from './projection-sync'

const image = document.querySelector<HTMLImageElement>('#published')
const container = document.getElementById('map-published')
const combat = document.getElementById('combat-published')
const revealHost = document.getElementById('reveals-published')
const revealTitle = document.getElementById('reveal-title')
if (!image || !container || !combat || !revealHost || !revealTitle)
  throw new Error('Surface de projection manquante.')
const output = image
const host = container
const overlay = combat
const root = createRoot(host)
const reveals = new RevealPlayer(revealHost, revealTitle, (id) =>
  invoke('projection_reveal_image', { id }),
)
let url = ''
let desired: Snapshot | undefined
let decoded: HTMLImageElement | undefined
let operation = 0
let sceneFade: Animation | undefined
let scheduledFade = false
let currentMap = ''

function neutral(clearReveals = true) {
  if (clearReveals) reveals.clear()
  sceneFade?.cancel()
  scheduledFade = false
  currentMap = ''
  operation++
  desired = undefined
  decoded = undefined
  output.hidden = true
  host.hidden = true
  overlay.hidden = true
  overlay.replaceChildren()
  root.render(null)
  output.removeAttribute('src')
  if (url) URL.revokeObjectURL(url)
  url = ''
}

function show(frame: Snapshot, media: HTMLImageElement) {
  overlay.replaceChildren()
  overlay.hidden = !frame.combat
  if (frame.combat) {
    if (frame.combat.round !== null) {
      const heading = document.createElement('h2')
      heading.textContent = 'Round ' + frame.combat.round
      overlay.append(heading)
    }
    const actors = document.createElement('ol')
    for (const actor of frame.combat.actors) {
      const entry = document.createElement('li')
      entry.textContent = [actor.name, ...actor.conditions].join(' · ')
      if (actor.active) entry.setAttribute('aria-current', 'step')
      actors.append(entry)
    }
    overlay.append(actors)
  }
  if (frame.map) {
    output.hidden = true
    const key = frame.imageToken + ':' + frame.mapVersion
    if (key !== currentMap) {
      flushSync(() =>
        root.render(
          <MapRenderer
            view={frame.map!}
            image={media}
            frame={frame.imageToken ?? undefined}
          />,
        ),
      )
      currentMap = key
    }
    host.hidden = false
  } else {
    host.hidden = true
    output.src = media.src
    output.hidden = false
  }

  if (scheduledFade) {
    scheduledFade = false
    if (
      !frame.frozen &&
      !window.matchMedia('(prefers-reduced-motion: reduce)').matches
    ) {
      sceneFade = (frame.map ? host : output).animate(
        [{ opacity: 0 }, { opacity: 1 }],
        { duration: 280, easing: 'ease-out' },
      )
    }
  }
}

function paint(frame: Snapshot) {
  if (frame.black || !frame.imageToken || !frame.imageMime) {
    neutral()
    return
  }
  if (frame.frozen) {
    sceneFade?.cancel()
    scheduledFade = false
  }
  reveals.render(
    frame.reveals ?? [],
    frame.title?.text ?? null,
    frame.frozen ?? false,
    frame.entrance,
  )
  if (desired?.imageToken === frame.imageToken) {
    desired = frame
    if (decoded) show(frame, decoded)
    return
  }
  neutral(false)
  scheduledFade = Boolean(frame.sceneFade)
  desired = frame
  const sequence = operation
  const mime = frame.imageMime
  void invoke<ArrayBuffer>('projection_image', { token: frame.imageToken })
    .then(async (bytes) => {
      if (operation !== sequence) return
      const resource = URL.createObjectURL(new Blob([bytes], { type: mime }))
      const media = new Image()
      try {
        media.src = resource
        await media.decode()
        if (operation === sequence && desired) {
          decoded = media
          url = resource
          show(desired, media)
        }
      } finally {
        if (url !== resource) URL.revokeObjectURL(resource)
      }
    })
    .catch(() => {
      if (operation === sequence) neutral()
    })
}

const sync = new ProjectionSync(
  () => invoke('projection_snapshot'),
  paint,
  neutral,
)

async function connect() {
  await listen<Snapshot>('dms-projection-black', ({ payload }) =>
    sync.security(payload),
  )
  await listen<Snapshot>(
    'dms-projection',
    ({ payload }) => void sync.receive(payload),
  )
  await sync.attach()
}

void connect().catch(neutral)
