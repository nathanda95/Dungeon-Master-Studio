export type NoteContext = { sessionId: string; sceneId: string | null }
export type Draft = { id: string; title: string; body: string }
type Pending = {
  context: NoteContext
  draft: Draft
  state: (status: string) => void
  timer?: ReturnType<typeof setTimeout>
}

export class NoteAutosave {
  private readonly pending = new Map<string, Pending>()
  private active?: Promise<void>

  constructor(
    private readonly save: (
      context: NoteContext,
      draft: Draft,
    ) => Promise<void>,
    private readonly delay = 450,
  ) {}

  enqueue(context: NoteContext, draft: Draft, state: Pending['state']) {
    const old = this.pending.get(draft.id)
    if (old) clearTimeout(old.timer)
    state('Modifications en attente')
    const entry: Pending = { context, draft, state }
    entry.timer = setTimeout(() => {
      void this.flush().catch(() => undefined)
    }, this.delay)
    this.pending.set(draft.id, entry)
  }

  private async drain() {
    while (this.pending.size) {
      const entry = this.pending.values().next().value as Pending
      clearTimeout(entry.timer)
      entry.state('Sauvegarde…')
      try {
        await this.save(entry.context, entry.draft)
      } catch (error) {
        entry.state('Échec de sauvegarde. Réessayez.')
        throw error
      }
      if (this.pending.get(entry.draft.id) === entry) {
        this.pending.delete(entry.draft.id)
        entry.state('Sauvegardée')
      }
    }
  }

  flush() {
    if (!this.active)
      this.active = this.drain().finally(() => {
        this.active = undefined
      })
    return this.active
  }
}
