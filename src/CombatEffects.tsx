import { useState } from 'react'
import { nullableNumber } from './Sheets'

export type Effect = {
  id: string
  name: string
  source: string | null
  notes: string
  isPublic: boolean
  remainingRounds: number | null
  expired: boolean
}

export function CombatEffects({
  conditions,
  concentration,
  save,
  remove,
}: {
  conditions: Effect[]
  concentration: Effect | null
  save: (draft: Record<string, unknown>) => void
  remove: (id: string, concentration: boolean) => void
}) {
  const [selection, setSelection] = useState('')
  const effect =
    selection === 'concentration'
      ? concentration
      : conditions.find(({ id }) => id === selection)
  return (
    <details>
      <summary>Conditions et concentration</summary>
      <ul className="studio-list">
        {[...conditions, ...(concentration ? [concentration] : [])].map(
          (item) => (
            <li key={item.id}>
              {item.name}
              {item === concentration ? ' · Concentration' : ''}
              {item.remainingRounds !== null &&
                (item.expired
                  ? ' · Durée écoulée'
                  : ' · ' + item.remainingRounds + ' round(s)')}
              {item.isPublic && ' · Visible joueurs'}
              <button
                onClick={() =>
                  setSelection(
                    item === concentration ? 'concentration' : item.id,
                  )
                }
              >
                Modifier
              </button>
              <button
                onClick={() => {
                  remove(item.id, item === concentration)
                  setSelection('')
                }}
              >
                Retirer
              </button>
            </li>
          ),
        )}
      </ul>
      <label>
        Effet{' '}
        <select
          value={selection}
          onChange={(event) => setSelection(event.target.value)}
        >
          <option value="">Nouvelle condition</option>
          <option value="concentration">
            {concentration
              ? 'Modifier la concentration'
              : 'Nouvelle concentration'}
          </option>
          {conditions.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
      <form
        className="combat-actions"
        key={JSON.stringify([selection, effect])}
        onSubmit={(event) => {
          event.preventDefault()
          const fields = new FormData(event.currentTarget)
          save({
            id: effect?.id ?? null,
            concentration: selection === 'concentration',
            name: fields.get('name'),
            source: fields.get('source'),
            notes: fields.get('notes') ?? '',
            public: fields.has('public'),
            remainingRounds: nullableNumber(fields, 'rounds'),
          })
        }}
      >
        <label>
          Nom{' '}
          <input
            name="name"
            required
            maxLength={120}
            defaultValue={effect?.name}
          />
        </label>
        <label>
          Source{' '}
          <input
            name="source"
            maxLength={120}
            defaultValue={effect?.source ?? ''}
          />
        </label>
        <label>
          Rounds restants{' '}
          <input
            name="rounds"
            type="number"
            min={0}
            defaultValue={effect?.remainingRounds ?? ''}
          />
        </label>
        {selection !== 'concentration' && (
          <label>
            Notes privées{' '}
            <input name="notes" maxLength={2000} defaultValue={effect?.notes} />
          </label>
        )}
        <label>
          <input
            name="public"
            type="checkbox"
            defaultChecked={effect?.isPublic}
          />{' '}
          Autoriser l’affichage public
        </label>
        <button>Enregistrer l’effet</button>
      </form>
    </details>
  )
}
