import { expect, test, vi } from 'vitest'
import { Replica, type Frame } from '../spikes/windows/replica'

const frame = (revision: number, streamId = 1): Frame => ({
  streamId,
  revision,
  value: revision,
})

test('applique une seule fois les révisions et ignore les trames de l’ancien flux', async () => {
  const observe = vi.fn()
  const replica = new Replica(async () => frame(0, 2), observe)
  await replica.attach()
  await replica.receive(frame(1))
  await replica.receive(frame(1, 2))
  await replica.receive(frame(1, 2))
  expect(observe.mock.calls).toEqual([
    [frame(0, 2), 'snapshot'],
    [frame(1, 2), 'applied'],
    [frame(1, 2), 'duplicate'],
  ])
})

test('resynchronise une lacune et vide le tampon pendant la lecture du snapshot', async () => {
  let resolve!: (value: Frame) => void
  const deferred = new Promise<Frame>((done) => {
    resolve = done
  })
  const snapshot = vi.fn((attach: boolean) =>
    attach ? Promise.resolve(frame(0)) : deferred,
  )
  const observe = vi.fn()
  const replica = new Replica(snapshot, observe)
  await replica.receive(frame(1))
  await replica.attach()
  const recovery = replica.receive(frame(3))
  await replica.receive(frame(4))
  resolve(frame(3))
  await recovery
  expect(snapshot.mock.calls).toEqual([[true], [false]])
  expect(observe.mock.calls).toEqual([
    [frame(0), 'snapshot'],
    [frame(1), 'applied'],
    [frame(3), 'gap'],
    [frame(3), 'snapshot'],
    [frame(4), 'applied'],
  ])
})
