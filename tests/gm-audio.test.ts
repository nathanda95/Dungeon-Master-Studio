import { expect, test, vi } from 'vitest'
import { GmAudio } from '../src/gm-audio'

function node() {
  return {
    connect: vi.fn((other: unknown) => other),
    disconnect: vi.fn(),
    gain: {
      value: 1,
      setTargetAtTime: vi.fn(),
      cancelScheduledValues: vi.fn(),
      setValueAtTime: vi.fn(),
      linearRampToValueAtTime: vi.fn(),
    },
  }
}

test('trois pistes partagent le même contexte et mute restaure le volume général', async () => {
  const levels: ReturnType<typeof node>[] = []
  const context = {
    currentTime: 1,
    destination: node(),
    resume: vi.fn(async () => {}),
    createGain: () => {
      const level = node()
      levels.push(level)
      return level
    },
    createMediaElementSource: () => node(),
  }
  const initialize = vi.fn(() => context as unknown as AudioContext)
  const makeMedia = vi.fn(() => {
    const media = {
      paused: true,
      loop: false,
      src: '',
      play: async () => {
        media.paused = false
      },
      pause: () => {
        media.paused = true
      },
      load: () => {},
      removeAttribute: () => {},
    }
    return media as unknown as HTMLAudioElement
  })
  const engine = new GmAudio(initialize, makeMedia, (id) => id)
  expect(initialize).not.toHaveBeenCalled()
  await engine.play('music', 'm', true, 0.5)
  await engine.play('ambience', 'a', true, 0.6)
  await engine.play('environment', 'e', false, 0.2)
  expect(initialize).toHaveBeenCalledTimes(1)
  expect(makeMedia).toHaveBeenCalledTimes(3)
  expect(engine.status('environment')).toBe('En lecture')
  expect(engine.crossfade('ambience', 'environment')).toBe(true)
  expect(levels[6].gain.linearRampToValueAtTime).toHaveBeenCalledWith(0, 3)
  engine.setGain('master', 0.35)
  engine.setMute(true)
  expect(levels[0].gain.setTargetAtTime).toHaveBeenLastCalledWith(0, 1, 0.02)
  engine.setMute(false)
  expect(levels[0].gain.setTargetAtTime).toHaveBeenLastCalledWith(0.35, 1, 0.02)
  engine.stopAll()
  expect(engine.status('music')).toBe('Arrêté')
})

test('les effets superposés, redémarrés ou ignorés libèrent leurs sources sans couper la musique', async () => {
  function source() {
    return {
      ...node(),
      start: vi.fn(),
      stop: vi.fn(),
      onended: null as (() => void) | null,
    }
  }
  const sources: ReturnType<typeof source>[] = []
  const context = {
    currentTime: 0,
    destination: node(),
    resume: vi.fn(async () => {}),
    createGain: node,
    createMediaElementSource: node,
    decodeAudioData: vi.fn(async () => ({ duration: 2 })),
    createBufferSource: () => {
      const current = source()
      sources.push(current)
      return current
    },
  }
  const media = {
    paused: false,
    play: vi.fn(async () => {}),
    pause: vi.fn(),
    load: vi.fn(),
    removeAttribute: vi.fn(),
  }
  const engine = new GmAudio(
    () => context as unknown as AudioContext,
    () => media as unknown as HTMLAudioElement,
    (id) => id,
    async () => new ArrayBuffer(16),
  )
  await engine.play('music', 'morceau', true, 1)
  await engine.triggerEffect('bouton', 'effet', 0.3, 'overlap')
  await engine.triggerEffect('bouton', 'effet', 0.3, 'ignore')
  expect(sources).toHaveLength(1)
  await engine.triggerEffect('bouton', 'effet', 0.3, 'overlap')
  expect(sources).toHaveLength(2)
  await engine.triggerEffect('bouton', 'effet', 0.3, 'restart')
  expect(sources[0].stop).toHaveBeenCalledOnce()
  expect(sources[1].disconnect).toHaveBeenCalledOnce()
  sources[2].onended?.()
  expect(engine.hasEffect('bouton')).toBe(false)
  await engine.triggerEffect('bouton', 'effet', 0.3, 'restart')
  engine.stopEffect('bouton')
  expect(sources[3].disconnect).toHaveBeenCalledOnce()
  expect(engine.status('music')).toBe('En lecture')
  expect(media.pause).not.toHaveBeenCalled()
})

test('appliquer deux fois le même preset garde un seul élément par canal', async () => {
  const context = {
    destination: node(),
    resume: vi.fn(async () => {}),
    createGain: node,
    createMediaElementSource: node,
  }
  const makeMedia = vi.fn(
    () =>
      ({
        play: vi.fn(async () => {}),
        pause: vi.fn(),
        removeAttribute: vi.fn(),
        load: vi.fn(),
      }) as unknown as HTMLAudioElement,
  )
  const engine = new GmAudio(
    () => context as unknown as AudioContext,
    makeMedia,
    (id) => id,
  )
  const tracks = [
    { assetId: 'chant', channel: 'music' as const, gain: 0.4, looping: true },
    { assetId: 'vent', channel: 'ambience' as const, gain: 0.7, looping: true },
  ]
  await engine.applyPreset(tracks)
  await engine.applyPreset(tracks)
  expect(makeMedia).toHaveBeenCalledTimes(2)
})
