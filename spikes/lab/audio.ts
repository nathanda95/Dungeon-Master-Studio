import { get } from './elements'

type Name = 'music' | 'ambience' | 'environment' | 'effect'
const tracks = new Map<
  Name,
  { media: HTMLAudioElement; gain: GainNode; url: string }
>()
const volume = get<HTMLInputElement>('volume')
const loop = get<HTMLInputElement>('loop')
const report = get('audio-report')
let output: { context: AudioContext; master: GainNode } | undefined

function log(message: string) {
  report.textContent = (report.textContent + message + '\n').slice(-4000)
}

async function play(name: Name, gain: number) {
  const file = get<HTMLInputElement>(name).files?.[0]
  if (!file || !output) return
  const previous = tracks.get(name)
  if (previous) {
    previous.media.pause()
    previous.gain.disconnect()
    previous.media.removeAttribute('src')
    previous.media.load()
    URL.revokeObjectURL(previous.url)
  }
  const url = URL.createObjectURL(file)
  const media = new Audio(url)
  media.loop = name !== 'effect' && loop.checked
  media.preload = 'metadata'
  const node = output.context.createGain()
  node.gain.value = gain
  output.context
    .createMediaElementSource(media)
    .connect(node)
    .connect(output.master)
  tracks.set(name, { media, gain: node, url })
  media.addEventListener('seeked', () =>
    log(`${file.name} · position ${media.currentTime.toFixed(2)} s`),
  )
  try {
    await media.play()
    log(
      `${file.name} · lecture · durée ${media.duration.toFixed(2)} s · boucle ${media.loop}`,
    )
  } catch (error) {
    log(`${file.name} · ${error}`)
  }
}

get('audio-start').addEventListener('click', async () => {
  if (!output) {
    const context = new AudioContext()
    const master = context.createGain()
    master.gain.value = Number(volume.value)
    master.connect(context.destination)
    output = { context, master }
  }
  try {
    await output.context.resume()
    await Promise.all([
      play('music', 0.4),
      play('ambience', 0.4),
      play('environment', 0.15),
    ])
  } catch (error) {
    log(String(error))
  }
})
get('audio-effect').addEventListener('click', () => {
  if (!output) {
    log('Démarrez d’abord la lecture.')
    return
  }
  void play('effect', 0.5).catch((error: unknown) => log(String(error)))
})
get('audio-stop').addEventListener('click', () => {
  for (const { media } of tracks.values()) media.pause()
  log('Lecture arrêtée.')
})
get('audio-seek').addEventListener('click', () => {
  for (const { media } of tracks.values()) {
    if (Number.isFinite(media.duration))
      media.currentTime = Math.min(
        media.currentTime + 10,
        Math.max(0, media.duration - 0.1),
      )
  }
})
get('audio-crossfade').addEventListener('click', () => {
  if (!output) return
  const time = output.context.currentTime
  const first = tracks.get('ambience')
  const second = tracks.get('environment')
  if (!first || !second) {
    log('Chargez les deux ambiances.')
    return
  }
  for (const [track, target] of [
    [first, 0],
    [second, 0.4],
  ] as const) {
    track.gain.gain.cancelAndHoldAtTime(time)
    track.gain.gain.linearRampToValueAtTime(target, time + 2)
  }
  log('Fondu de 2 s programmé.')
})
volume.addEventListener('input', () => {
  if (output)
    output.master.gain.setTargetAtTime(
      Number(volume.value),
      output.context.currentTime,
      0.025,
    )
})
loop.addEventListener('change', () => {
  for (const [name, { media }] of tracks)
    media.loop = name !== 'effect' && loop.checked
})
