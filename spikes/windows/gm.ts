import { invoke } from '@tauri-apps/api/core'

type Position = { x: number; y: number }
type Size = { width: number; height: number }
type Monitor = {
  name: string | null
  size: Size
  position: Position
  workArea: { position: Position; size: Size }
  scaleFactor: number
}
type Probe = 'acl_denied' | 'unexpected_error' | 'unexpected_success'
type Snapshot = {
  gmLabel: string
  screens: { key: string; monitor: Monitor }[]
  player: {
    label: string
    fullscreen: boolean
    visible: boolean
    position: Position
    size: Size
    currentMonitor: Monitor | null
  } | null
  probe: Probe | null
}

function element<T extends HTMLElement>(id: string) {
  const found = document.getElementById(id)
  if (!found) throw new Error(`Élément du banc d’essai introuvable : ${id}`)
  return found as T
}

const screens = element<HTMLSelectElement>('screen')
const refreshButton = element<HTMLButtonElement>('refresh')
const openButton = element<HTMLButtonElement>('open')
const fullscreenButton = element<HTMLButtonElement>('fullscreen')
const windowedButton = element<HTMLButtonElement>('windowed')
const closeButton = element<HTMLButtonElement>('close')
const probeButton = element<HTMLButtonElement>('probe')
const message = element('message')
const measurements = element('measurements')

const probeLabels: Record<Probe, string> = {
  acl_denied: 'Refus ACL confirmé depuis player.',
  unexpected_error: 'Erreur inattendue depuis player. Refus ACL non établi.',
  unexpected_success: 'ÉCHEC : la commande MJ a abouti depuis player.',
}

function geometry(position: Position, size: Size) {
  return `(${position.x}, ${position.y}) · ${size.width} × ${size.height} px`
}

function screenDescription(monitor: Monitor) {
  return `${monitor.name || 'Écran sans nom'} · ${geometry(monitor.position, monitor.size)} · ${Math.round(monitor.scaleFactor * 100)} %`
}

let latest: Snapshot | undefined
let busy = false

function updateControls() {
  const player = latest?.player
  refreshButton.disabled = busy
  screens.disabled = busy || !latest?.screens.length
  openButton.disabled = busy || !screens.value || Boolean(player)
  fullscreenButton.disabled =
    busy || !screens.value || !player || player.fullscreen
  windowedButton.disabled = busy || !player?.fullscreen
  closeButton.disabled = busy || !player
  probeButton.disabled = busy
}

function render(snapshot: Snapshot) {
  const previous = screens.value
  const options = snapshot.screens.map(
    ({ key, monitor }) => new Option(screenDescription(monitor), key),
  )
  screens.replaceChildren(new Option('Choisir un écran', ''), ...options)
  if (snapshot.screens.some(({ key }) => key === previous))
    screens.value = previous
  const player = snapshot.player
  const lines = [
    `Fenêtre privée : ${snapshot.gmLabel}`,
    player
      ? `Fenêtre publique : ${player.label} · ${player.visible ? 'visible' : 'masquée'} · ${player.fullscreen ? 'plein écran' : 'fenêtrée'}`
      : 'Fenêtre publique : fermée',
    ...(player
      ? [
          `Géométrie : ${geometry(player.position, player.size)}`,
          `Écran observé : ${player.currentMonitor ? screenDescription(player.currentMonitor) : 'indéterminé'}`,
        ]
      : []),
    `Sonde MJ depuis player : ${snapshot.probe ? probeLabels[snapshot.probe] : 'aucun résultat'}`,
    '',
    ...snapshot.screens.map(
      ({ monitor }) =>
        `${screenDescription(monitor)} · zone de travail ${geometry(monitor.workArea.position, monitor.workArea.size)}`,
    ),
  ]
  measurements.textContent = lines.join('\n')
}

async function run(command?: string, args?: Record<string, unknown>) {
  if (busy) return
  busy = true
  updateControls()
  message.textContent = ''
  try {
    if (command) {
      const result = await invoke<string | null>(command, args)
      if (typeof result === 'string') message.textContent = result
    }
    latest = await invoke<Snapshot>('spike_status')
    render(latest)
  } catch (error) {
    message.textContent = String(error)
  } finally {
    busy = false
    updateControls()
  }
}

screens.addEventListener('change', updateControls)
refreshButton.addEventListener('click', () => void run())
openButton.addEventListener(
  'click',
  () => void run('spike_open', { key: screens.value }),
)
fullscreenButton.addEventListener(
  'click',
  () => void run('spike_fullscreen', { key: screens.value, enabled: true }),
)
windowedButton.addEventListener(
  'click',
  () => void run('spike_fullscreen', { key: screens.value, enabled: false }),
)
closeButton.addEventListener('click', () => void run('spike_close'))
probeButton.addEventListener('click', () => void run('spike_gm_probe'))

void run()
