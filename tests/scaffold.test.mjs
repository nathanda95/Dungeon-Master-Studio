import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { URL } from 'node:url'
import { test } from 'vitest'

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8')
const config = JSON.parse(read('../src-tauri/tauri.conf.json'))
const gm = JSON.parse(read('../src-tauri/capabilities/gm.json'))
const spike = JSON.parse(read('../src-tauri/tauri.spike.conf.json'))

test('seule la fenêtre MJ locale est déclarée, sans permission IPC', () => {
  assert.deepEqual(
    config.app.windows.map(({ label }) => label),
    ['gm'],
  )
  assert.deepEqual(config.app.security.capabilities, [gm.identifier])
  assert.deepEqual(gm.windows, ['gm'])
  assert.deepEqual(gm.permissions, [])
  assert.equal(gm.remote, undefined)
})

test('la production utilise les fichiers embarqués et interdit les connexions', () => {
  assert.equal(config.app.windows[0].url ?? 'index.html', 'index.html')
  assert.equal(config.build.frontendDist, '../dist')
  assert.match(config.app.security.csp, /(?:^|; )connect-src 'none'(?:;|$)/)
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
