import { afterEach, expect, test, vi } from 'vitest'
import { NoteAutosave } from '../src/note-autosave'

const context = { sessionId: 'session', sceneId: 'scene' }
const note = { id: 'note', title: 'Préparation', body: 'privée' }
afterEach(() => vi.useRealTimers())

test('regroupe les frappes et vide le brouillon lors d’une demande de fermeture', async () => {
  vi.useFakeTimers()
  const writer = vi.fn(async () => {})
  const autosave = new NoteAutosave(writer)
  autosave.enqueue(context, note, vi.fn())
  autosave.enqueue(context, { ...note, body: 'dernière version' }, vi.fn())
  await vi.advanceTimersByTimeAsync(200)
  expect(writer).not.toHaveBeenCalled()
  await autosave.flush()
  expect(writer).toHaveBeenCalledExactlyOnceWith(context, {
    ...note,
    body: 'dernière version',
  })
  await vi.advanceTimersByTimeAsync(500)
  expect(writer).toHaveBeenCalledTimes(1)
})

test('un échec garde le brouillon pour la tentative suivante', async () => {
  vi.useFakeTimers()
  const writer = vi
    .fn()
    .mockRejectedValueOnce(Error('Disque'))
    .mockResolvedValueOnce(undefined)
  const autosave = new NoteAutosave(writer)
  const status = vi.fn()
  autosave.enqueue(context, note, status)
  await expect(autosave.flush()).rejects.toThrow('Disque')
  expect(status).toHaveBeenLastCalledWith('Échec de sauvegarde. Réessayez.')
  await autosave.flush()
  expect(writer).toHaveBeenCalledTimes(2)
  expect(status).toHaveBeenLastCalledWith('Sauvegardée')
})
