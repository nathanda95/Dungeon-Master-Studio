import { useEffect, useRef, useState } from 'react'
import { command, errorMessage } from './desktop'
import {
  type Draft,
  type NoteAutosave,
  type NoteContext,
} from './note-autosave'
import { Control, Disclosure } from './obsidian'
import { NotebookPen } from 'lucide-react'

type Note = Draft & { updatedAtMs: number }

export function Journal({
  autosave,
  sessionId,
  sceneId,
}: {
  autosave: NoteAutosave
  sessionId: string
  sceneId: string | null
}) {
  const [scope, setScope] = useState<'session' | 'scene'>('session')
  const [notes, setNotes] = useState<Note[]>([])
  const [draft, setDraft] = useState<Draft>()
  const [status, setStatus] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(true)
  const generation = useRef(0)
  const target = scope === 'scene' ? sceneId : null
  const context: NoteContext = { sessionId, sceneId: target }

  useEffect(() => {
    const current = ++generation.current
    setNotes([])
    setDraft(undefined)
    setBusy(true)
    setError('')
    setStatus('')
    void autosave
      .flush()
      .then(() =>
        command<Note[]>('journal_notes', {
          context: { sessionId, sceneId: target },
        }),
      )
      .then((list) => {
        if (current === generation.current) setNotes(list)
      })
      .catch((cause: unknown) => {
        if (current === generation.current) setError(errorMessage(cause))
      })
      .finally(() => {
        if (current === generation.current) setBusy(false)
      })
    return () => {
      generation.current++
      void autosave.flush().catch(() => undefined)
    }
  }, [autosave, sessionId, target])

  function update(value: Draft) {
    setDraft(value)
    const current = generation.current
    setNotes((previous) =>
      previous.map((entry) =>
        entry.id === value.id ? { ...value, updatedAtMs: Date.now() } : entry,
      ),
    )
    const { id, title, body } = value
    autosave.enqueue(context, { id, title, body }, (status) => {
      if (current === generation.current) setStatus(status)
    })
  }

  async function create() {
    const current = generation.current
    try {
      const id = await command<string>('journal_new_id')
      if (current !== generation.current) return
      const note = {
        id,
        title: 'Nouvelle note',
        body: '',
        updatedAtMs: Date.now(),
      }
      setNotes((previous) => [note, ...previous])
      update(note)
    } catch (cause) {
      setError(errorMessage(cause))
    }
  }

  async function remove() {
    if (!draft || !window.confirm('Supprimer cette note privée ?')) return
    const id = draft.id
    const current = generation.current
    try {
      await autosave.flush()
      await command('journal_delete', { context, id })
      if (current !== generation.current) return
      setDraft(undefined)
      setNotes((previous) => previous.filter((entry) => entry.id !== id))
      setStatus('Note supprimée.')
    } catch (cause) {
      setError(errorMessage(cause))
    }
  }

  return (
    <Disclosure title="Journal privé" icon={NotebookPen} className="journal">
      <div className="studio-form">
        <label>
          Contexte
          <select
            value={target ? 'scene' : 'session'}
            onChange={(event) =>
              setScope(event.target.value as 'scene' | 'session')
            }
          >
            <option value="session">Session</option>
            <option value="scene" disabled={!sceneId}>
              Scène préparée
            </option>
          </select>
        </label>
        <Control disabled={busy} onClick={() => void create()}>
          Nouvelle note
        </Control>
        <label>
          Historique
          <select
            disabled={busy}
            value={draft?.id ?? ''}
            onChange={(event) => {
              setDraft(notes.find((note) => note.id === event.target.value))
            }}
          >
            <option value="">Choisir une note</option>
            {notes.map((note) => (
              <option key={note.id} value={note.id}>
                {note.title || 'Sans titre'} ·{' '}
                {new Date(note.updatedAtMs).toLocaleString('fr-FR')}
              </option>
            ))}
          </select>
        </label>
        {draft && (
          <>
            <label>
              Titre
              <input
                required
                maxLength={120}
                value={draft.title}
                onChange={(event) =>
                  update({ ...draft, title: event.target.value })
                }
              />
            </label>
            <label>
              Note privée
              <textarea
                value={draft.body}
                maxLength={65_536}
                rows={6}
                onChange={(event) =>
                  update({ ...draft, body: event.target.value })
                }
              />
            </label>
            <div className="studio-actions">
              <Control
                onClick={() =>
                  void autosave
                    .flush()
                    .then(() => setError(''))
                    .catch((cause: unknown) => setError(errorMessage(cause)))
                }
              >
                Enregistrer
              </Control>
              <Control onClick={() => void remove()}>Supprimer</Control>
            </div>
          </>
        )}
        <p role="status">{status}</p>
        {error && <p role="alert">{error}</p>}
      </div>
    </Disclosure>
  )
}
