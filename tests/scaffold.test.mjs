import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { URL } from 'node:url'
import { test } from 'vitest'

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8')
const config = JSON.parse(read('../src-tauri/tauri.conf.json'))
const gm = JSON.parse(read('../src-tauri/capabilities/gm.json'))
const player = JSON.parse(read('../src-tauri/capabilities/player.json'))
const spike = JSON.parse(read('../src-tauri/tauri.spike.conf.json'))

test('seule la fenêtre MJ ouvre au démarrage et le joueur ne reçoit que son contrat public', () => {
  assert.deepEqual(
    config.app.windows.map(({ label }) => label),
    ['gm'],
  )
  assert.deepEqual(config.app.security.capabilities, [
    gm.identifier,
    player.identifier,
  ])
  assert.deepEqual(gm.windows, ['gm'])
  assert.deepEqual(gm.permissions, [
    'gm-workspace',
    'core:event:allow-listen',
    'core:event:allow-unlisten',
  ])
  assert.deepEqual(player.windows, ['player'])
  assert.deepEqual(player.permissions, [
    'player-state',
    'player-projection',
    'core:event:allow-listen',
  ])
  assert.equal(player.remote, undefined)
  assert.match(
    read('../src-tauri/permissions/production.toml'),
    /identifier = "player-state"[\s\S]*commands\.allow = \["player_state"\]/,
  )
  assert.equal(gm.remote, undefined)
})

test('la production utilise les fichiers embarqués et interdit les connexions', () => {
  assert.equal(config.app.windows[0].url ?? 'index.html', 'index.html')
  assert.equal(config.build.frontendDist, '../dist')
  assert.match(
    config.app.security.csp,
    /(?:^|; )connect-src ipc: http:\/\/ipc\.localhost(?:;|$)/,
  )
  assert.equal(new URL(config.build.devUrl).hostname, '127.0.0.1')
  assert.match(read('../index.html'), /<html lang="fr">/)
})

test('le banc d’essai utilise ses propres pages et des capacités à labels exacts', () => {
  assert.notEqual(spike.identifier, config.identifier)
  assert.notEqual(spike.build.frontendDist, config.build.frontendDist)
  assert.deepEqual(
    spike.app.windows.map(({ label }) => label),
    ['gm'],
  )
  assert.deepEqual(
    spike.app.security.capabilities.map(({ windows, permissions }) => ({
      windows,
      permissions,
    })),
    [
      { windows: ['gm'], permissions: ['window-spike-gm'] },
      { windows: ['player'], permissions: ['window-spike-player'] },
    ],
  )
})
