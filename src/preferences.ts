import type { RevealStyle, RevealAnimation } from './reveal-layout'

export const defaults = {
  screen: '',
  fogOpacity: 0.65,
  compact: false,
  reducedMotion: false,
  blackoutKey: 'B',
  muteKey: 'M',
  revealStyle: 'raw' as RevealStyle,
  revealAnimation: 'drop' as RevealAnimation,
  sceneFade: false,
}

type Preferences = typeof defaults
const key = 'dms-preferences-v1'

export function preferences(): Preferences {
  try {
    const saved: Partial<Preferences> = JSON.parse(
      localStorage.getItem(key) ?? '{}',
    )
    return {
      screen: typeof saved.screen === 'string' ? saved.screen : defaults.screen,
      fogOpacity:
        typeof saved.fogOpacity === 'number' &&
        saved.fogOpacity >= 0.1 &&
        saved.fogOpacity <= 1
          ? saved.fogOpacity
          : defaults.fogOpacity,
      compact: saved.compact === true,
      reducedMotion: saved.reducedMotion === true,
      ...(keyProblem(
        saved.blackoutKey ?? defaults.blackoutKey,
        saved.muteKey ?? defaults.muteKey,
      )
        ? { blackoutKey: defaults.blackoutKey, muteKey: defaults.muteKey }
        : {
            blackoutKey: saved.blackoutKey ?? defaults.blackoutKey,
            muteKey: saved.muteKey ?? defaults.muteKey,
          }),
      revealStyle:
        saved.revealStyle === 'frame' || saved.revealStyle === 'shadow'
          ? saved.revealStyle
          : 'raw',
      revealAnimation:
        saved.revealAnimation === 'instant' || saved.revealAnimation === 'fade'
          ? saved.revealAnimation
          : 'drop',
      sceneFade: saved.sceneFade === true,
    }
  } catch {
    return { ...defaults }
  }
}

export function savePreferences(changes: Partial<Preferences>) {
  try {
    localStorage.setItem(key, JSON.stringify({ ...preferences(), ...changes }))
    return true
  } catch {
    return false
  }
}

export function keyProblem(blackout: string, mute: string) {
  if (!/^[A-Z]$/.test(blackout) || !/^[A-Z]$/.test(mute))
    return 'Choisissez des lettres de A à Z. Les chiffres sont réservés au soundboard.'
  if (blackout === mute)
    return 'Les deux commandes utilisent déjà le même raccourci.'
  return ''
}

export function shortcut(event: KeyboardEvent, keys = preferences()) {
  if (
    !event.altKey ||
    event.ctrlKey ||
    event.metaKey ||
    event.shiftKey ||
    event.repeat ||
    event.isComposing
  )
    return
  if (event.code === 'Key' + keys.blackoutKey) return 'blackout'
  if (
    event.target instanceof Element &&
    event.target.closest(
      'input, textarea, select, [contenteditable], [role="textbox"]',
    )
  )
    return
  if (event.code === 'Key' + keys.muteKey) return 'mute'
}
