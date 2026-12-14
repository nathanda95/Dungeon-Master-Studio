import { convertFileSrc } from '@tauri-apps/api/core'
import { command, errorMessage } from './desktop'
import { nextPlaylistIndex, playlistOrder, type PlaylistMode } from './playlist'

export const channels = ['music', 'ambience', 'environment', 'effects'] as const
export type Channel = (typeof channels)[number]
type Preferences = { master: number; channels: Record<Channel, number> }
type Track = {
  element: HTMLAudioElement
  source: MediaElementAudioSourceNode
  gain: GainNode
  id: string
  objectUrl?: string
  ended?: () => void
}

export type RepeatEffect = 'overlap' | 'restart' | 'ignore'
export type AudioItem = { assetId: string; mimeType?: string }
export type PresetTrack = AudioItem & {
  channel: Exclude<Channel, 'effects'>
  gain: number
  looping: boolean
}
type EffectGroup = {
  pending: number
  nodes: Set<{ source: AudioBufferSourceNode; release: () => void }>
}

const storageKey = 'dms-audio-gains-v1'
const gain = (value: number) =>
  Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0

function preferences(): Preferences {
  const defaults = {
    master: 0.6,
    channels: { music: 0.55, ambience: 0.55, environment: 0.55, effects: 0.55 },
  }
  try {
    const stored = JSON.parse(
      localStorage.getItem(storageKey) ?? '{}',
    ) as Partial<Preferences>
    return {
      master: gain(stored.master ?? defaults.master),
      channels: Object.fromEntries(
        channels.map((channel) => [
          channel,
          gain(stored.channels?.[channel] ?? defaults.channels[channel]),
        ]),
      ) as Preferences['channels'],
    }
  } catch {
    return defaults
  }
}

export class GmAudio {
  readonly levels = preferences()
  muted = false
  private context?: AudioContext
  private master?: GainNode
  private mixer = new Map<Channel, GainNode>()
  private tracks = new Map<Channel, Track>()
  private effects = new Map<string, EffectGroup>()
  private playlistVersion = 0
  private audioError = ''
  private listeners = new Set<() => void>()

  get lastError() {
    return this.audioError
  }

  subscribe(listener: () => void) {
    this.listeners.add(listener)
    return () => {
      this.listeners.delete(listener)
    }
  }
  private versions = new Map<Channel, number>()

  constructor(
    private readonly audioContext = () => new AudioContext(),
    private readonly element = () => new Audio(),
    private readonly uri = (id: string) => convertFileSrc(id, 'dms-audio'),
    private readonly loadEffect = (id: string) =>
      command<ArrayBuffer>('preview_asset', { id }),
    private readonly uriFallback = (id: string) =>
      command<ArrayBuffer>('preview_asset', { id }),
  ) {}

  private async unlock() {
    if (!this.context) {
      const context = this.audioContext()
      this.context = context
      this.master = context.createGain()
      this.master.gain.value = this.muted ? 0 : this.levels.master
      this.master.connect(context.destination)
      for (const channel of channels) {
        const node = context.createGain()
        node.gain.value = this.levels.channels[channel]
        node.connect(this.master)
        this.mixer.set(channel, node)
      }
    }
    await this.context.resume()
    return this.context
  }

  async triggerEffect(
    key: string,
    id: string,
    trackLevel: number,
    behavior: RepeatEffect,
  ) {
    let group = this.effects.get(key)
    if (group && behavior === 'ignore') return
    if (group && behavior === 'restart') {
      this.stopEffect(key)
      group = undefined
    }
    const active: EffectGroup = group ?? { pending: 0, nodes: new Set() }
    if (active.pending + active.nodes.size >= 16)
      throw Error('Trop d’effets simultanés pour ce bouton.')
    this.effects.set(key, active)
    active.pending++
    try {
      const ctx = await this.unlock()
      if (this.effects.get(key) !== active) return
      const bytes = await this.loadEffect(id)
      if (this.effects.get(key) !== active) return
      if (bytes.byteLength > 4 * 1024 * 1024)
        throw Error('Effet limité à 4 Mio.')
      const decoded = await ctx.decodeAudioData(bytes)
      if (this.effects.get(key) !== active) return
      if (decoded.duration > 30) throw Error('Effet limité à 30 secondes.')
      const source = ctx.createBufferSource()
      const level = ctx.createGain()
      level.gain.value = gain(trackLevel)
      source.buffer = decoded
      source.connect(level).connect(this.mixer.get('effects')!)
      const node = {
        source,
        release: () => {
          source.onended = null
          source.disconnect()
          level.disconnect()
          active.nodes.delete(node)
          if (
            active.pending === 0 &&
            active.nodes.size === 0 &&
            this.effects.get(key) === active
          )
            this.effects.delete(key)
        },
      }
      active.nodes.add(node)
      source.onended = node.release
      try {
        source.start()
      } catch (error) {
        node.release()
        throw error
      }
    } finally {
      active.pending--
      if (
        active.pending === 0 &&
        active.nodes.size === 0 &&
        this.effects.get(key) === active
      )
        this.effects.delete(key)
    }
  }

  stopEffect(key: string) {
    const group = this.effects.get(key)
    if (!group) return
    this.effects.delete(key)
    for (const effect of group.nodes) {
      effect.source.stop()
      effect.release()
    }
  }

  hasEffect(key: string) {
    return this.effects.has(key)
  }

  async play(
    channel: Channel,
    id: string,
    loop: boolean,
    trackLevel: number,
    mime = 'audio/wav',
  ) {
    if (channel === 'effects') {
      await this.triggerEffect('jukebox:' + id, id, trackLevel, 'overlap')
      return
    }
    if (channel === 'music') this.clearPlaylist()
    await this.playMedia(channel, id, loop, trackLevel, mime)
  }

  async playPlaylist(
    items: AudioItem[],
    mode: PlaylistMode,
    loopError?: (error: string) => void,
  ) {
    if (!items.length) return
    this.clearPlaylist()
    const version = this.playlistVersion
    this.audioError = ''
    const order = playlistOrder(items.length, mode)
    const advance = async (position: number) => {
      if (version !== this.playlistVersion) return
      const item = items[order[position]]
      const existing = this.tracks.get('music')
      if (existing?.id === item.assetId) existing.element.currentTime = 0
      await this.playMedia(
        'music',
        item.assetId,
        false,
        1,
        item.mimeType ?? 'audio/wav',
      )
      const track = this.tracks.get('music')
      if (
        !track ||
        track.id !== item.assetId ||
        version !== this.playlistVersion
      )
        return
      if (track.ended) track.element.removeEventListener('ended', track.ended)
      track.ended = () => {
        const next = nextPlaylistIndex(position, order.length, mode)
        if (next === undefined) {
          this.stop('music')
          return
        }
        void advance(next).catch((cause: unknown) => {
          this.audioError = errorMessage(cause)
          loopError?.(this.audioError)
        })
      }
      track.element.addEventListener('ended', track.ended, { once: true })
    }
    await advance(0)
  }

  async applyPreset(tracks: PresetTrack[]) {
    await Promise.all(
      tracks.map((track) =>
        this.play(
          track.channel,
          track.assetId,
          track.looping,
          track.gain,
          track.mimeType,
        ),
      ),
    )
  }

  private clearPlaylist() {
    this.playlistVersion++
    const track = this.tracks.get('music')
    if (track?.ended) {
      track.element.removeEventListener('ended', track.ended)
      track.ended = undefined
    }
  }

  private async playMedia(
    channel: Exclude<Channel, 'effects'>,
    id: string,
    loop: boolean,
    trackLevel: number,
    mime: string,
  ) {
    const version = (this.versions.get(channel) ?? 0) + 1
    this.versions.set(channel, version)
    const ctx = await this.unlock()
    if (this.versions.get(channel) !== version) return
    let track = this.tracks.get(channel)
    if (!track || track.id !== id) {
      this.discard(channel)
      const media = this.element()
      media.crossOrigin = 'anonymous'
      media.preload = 'metadata'
      media.src = this.uri(id)
      const source = ctx.createMediaElementSource(media)
      const level = ctx.createGain()
      source.connect(level).connect(this.mixer.get(channel)!)
      track = { element: media, source, gain: level, id }
      this.tracks.set(channel, track)
    }
    track.element.loop = loop
    track.gain.gain.value = gain(trackLevel)
    try {
      await track.element.play()
    } catch (error) {
      if (
        this.versions.get(channel) !== version ||
        this.tracks.get(channel) !== track
      )
        return
      if (track.objectUrl) {
        this.stop(channel)
        throw error
      }
      try {
        const bytes = await this.uriFallback(id)
        if (
          this.versions.get(channel) !== version ||
          this.tracks.get(channel) !== track
        )
          return
        track.objectUrl = URL.createObjectURL(new Blob([bytes], { type: mime }))
        track.element.src = track.objectUrl
        await track.element.play()
      } catch (cause) {
        if (this.tracks.get(channel) === track) this.stop(channel)
        throw cause
      }
    }
  }

  pause(channel: Channel) {
    this.tracks.get(channel)?.element.pause()
  }

  stop(channel: Channel) {
    if (channel === 'effects') {
      for (const key of this.effects.keys()) this.stopEffect(key)
      return
    }
    if (channel === 'music') this.clearPlaylist()
    this.versions.set(channel, (this.versions.get(channel) ?? 0) + 1)
    this.discard(channel)
  }

  private discard(channel: Channel) {
    const track = this.tracks.get(channel)
    if (!track) return
    track.element.pause()
    if (track.ended) track.element.removeEventListener('ended', track.ended)
    track.element.removeAttribute('src')
    track.element.load()
    if (track.objectUrl) URL.revokeObjectURL(track.objectUrl)
    track.source.disconnect()
    track.gain.disconnect()
    this.tracks.delete(channel)
  }

  stopAll() {
    for (const channel of channels) this.stop(channel)
  }

  status(channel: Channel) {
    const media = this.tracks.get(channel)?.element
    if (channel === 'effects')
      return this.effects.size ? 'En lecture' : 'Arrêté'
    if (media?.error) return 'Erreur de lecture'
    return !media ? 'Arrêté' : media.paused ? 'En pause' : 'En lecture'
  }

  trackId(channel: Channel) {
    return this.tracks.get(channel)?.id
  }

  seek(channel: Channel, by: number) {
    const media = this.tracks.get(channel)?.element
    if (media && Number.isFinite(media.duration))
      media.currentTime = Math.max(
        0,
        Math.min(media.duration, media.currentTime + by),
      )
  }

  loop(channel: Channel, value: boolean) {
    const media = this.tracks.get(channel)?.element
    if (media) media.loop = value
  }

  trackGain(channel: Channel, value: number) {
    const track = this.tracks.get(channel)
    if (track) track.gain.gain.value = gain(value)
  }

  setGain(channel: Channel | 'master', value: number) {
    const normalized = gain(value)
    if (channel === 'master') this.levels.master = normalized
    else this.levels.channels[channel] = normalized
    this.applyGain(channel)
    try {
      localStorage.setItem(storageKey, JSON.stringify(this.levels))
    } catch {
      /* Runtime playback remains available. */
    }
  }

  resetGains() {
    this.setGain('master', 0.6)
    for (const channel of channels) this.setGain(channel, 0.55)
  }

  setMute(value: boolean) {
    this.muted = value
    this.applyGain('master')
    for (const listener of this.listeners) listener()
  }

  private applyGain(channel: Channel | 'master') {
    const parameter = (
      channel === 'master' ? this.master : this.mixer.get(channel)
    )?.gain
    if (!parameter || !this.context) return
    const now = this.context.currentTime
    parameter.cancelScheduledValues(now)
    parameter.setTargetAtTime(
      channel === 'master'
        ? this.muted
          ? 0
          : this.levels.master
        : this.levels.channels[channel],
      now,
      0.02,
    )
  }

  crossfade(from: Channel, to: Channel, duration = 2) {
    if (!this.context || !this.tracks.has(from) || !this.tracks.has(to))
      return false
    this.fade(from, 0, duration)
    this.fade(to, 1, duration)
    return true
  }

  fade(channel: Channel, target: number, duration = 2) {
    const node = this.tracks.get(channel)?.gain.gain
    if (!node || !this.context) return
    const now = this.context.currentTime
    node.cancelScheduledValues(now)
    node.setValueAtTime(node.value, now)
    node.linearRampToValueAtTime(gain(target), now + duration)
  }
}
