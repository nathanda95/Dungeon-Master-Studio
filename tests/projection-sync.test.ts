import { expect, test, vi } from 'vitest'
import { ProjectionSync, type Snapshot } from '../src/projection-sync'

const frame = (revision: number, black = false, streamId = 1): Snapshot => ({
  revision,
  black,
  streamId,
  imageMime: black ? null : 'image/png',
  imageToken: black ? null : 'image',
})

test('un noir prioritaire écarte un instantané plus ancien et les doublons', async () => {
  let settle!: (frame: Snapshot) => void
  const snapshot = new Promise<Snapshot>((resolve) => {
    settle = resolve
  })
  const paint = vi.fn()
  const sync = new ProjectionSync(() => snapshot, paint, vi.fn())
  const attach = sync.attach()
  await sync.receive(frame(2))
  sync.security(frame(3, true))
  settle(frame(1))
  await attach
  await sync.receive(frame(3, true))
  await sync.receive(frame(2))
  expect(paint.mock.calls).toEqual([[frame(3, true)]])
})

test('une lacune reconstruit le nouvel état et écarte le flux précédent', async () => {
  const load = vi
    .fn()
    .mockResolvedValueOnce(frame(0))
    .mockResolvedValueOnce(frame(4, false, 2))
  const paint = vi.fn()
  const neutral = vi.fn()
  const sync = new ProjectionSync(load, paint, neutral)
  await sync.attach()
  await sync.receive(frame(4, false, 2))
  await sync.receive(frame(99))
  expect(load).toHaveBeenCalledTimes(2)
  expect(neutral).toHaveBeenCalledTimes(1)
  expect(paint.mock.calls).toEqual([[frame(0)], [frame(4, false, 2)]])
})
