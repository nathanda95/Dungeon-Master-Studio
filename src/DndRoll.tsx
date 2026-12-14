import { useState } from 'react'
import { command, errorMessage } from './desktop'
import {
  abilityLabels,
  skillLabels,
  type Ability,
  type Skill,
  type Dnd2024Profile,
} from './dnd2024'

type Result = {
  abilityModifier: number
  trainingBonus: number
  adjustment: number
  exhaustionPenalty: number
  total: number
  threshold: number
  probability: number | null
  finalResult: number | null
  success: boolean | null
}

type Entry = {
  id: string
  name: string
  level: number | null
  profile: Dnd2024Profile
}

export function DndRoll({ entries }: { entries: Entry[] }) {
  const [mode, setMode] = useState('ability')
  const [ability, setAbility] = useState<Ability>('strength')
  const [skill, setSkill] = useState<Skill>('athletics')
  const [results, setResults] = useState<
    { entry: Entry; result?: Result; error?: string }[]
  >([])
  const [busy, setBusy] = useState(false)
  const [difficulty, setDifficulty] = useState(10)
  const [dc, setDc] = useState(10)
  const labels = [
    'Très facile',
    'Facile',
    'Moyenne',
    'Difficile',
    'Très difficile',
    'Quasi impossible',
  ]

  return (
    <details className="card studio-card">
      <summary>Assistant de jets physiques</summary>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          const fields = new FormData(event.currentTarget)
          const request = {
            ability,
            target:
              mode === 'skill'
                ? { kind: mode, skill }
                : mode === 'tool'
                  ? {
                      kind: mode,
                      proficient: fields.has('tool'),
                      skill: fields.has('toolSkill') ? skill : null,
                    }
                  : { kind: mode },
            dc,
            adjustment: Number(fields.get('adjustment')),
            advantage: fields.has('advantage'),
            disadvantage: fields.has('disadvantage'),
            variable: fields.has('variable'),
            conditionalDistribution: fields.has('conditional'),
          }
          setBusy(true)
          void Promise.all(
            entries
              .filter((entry) => fields.has('include-' + entry.id))
              .map(async (entry) => {
                const numeric = (name: string) => {
                  const value = fields.get(name + entry.id)
                  return value == null || value === '' ? null : Number(value)
                }
                try {
                  const result = await command<Result>('dnd_check', {
                    profile: entry.profile,
                    level: entry.level,
                    request: {
                      ...request,
                      exhaustion: numeric('exhaustion-') ?? 0,
                      physicalRoll: numeric('roll-'),
                      physicalBonus: numeric('bonus-'),
                    },
                  })
                  return { entry, result }
                } catch (error) {
                  return { entry, error: errorMessage(error) }
                }
              }),
          )
            .then(setResults)
            .finally(() => setBusy(false))
        }}
      >
        <div className="combat-actions">
          <label>
            Test{' '}
            <select
              value={mode}
              onChange={(event) => {
                setMode(event.target.value)
                if (event.target.value === 'skill')
                  setAbility(skillLabels[skill][1])
              }}
            >
              <option value="ability">Caractéristique</option>
              <option value="skill">Compétence</option>
              <option value="save">Sauvegarde</option>
              <option value="tool">Outil</option>
            </select>
          </label>
          {(mode === 'skill' || mode === 'tool') && (
            <label>
              Compétence{' '}
              <select
                value={skill}
                onChange={(event) => {
                  const key = event.target.value as Skill
                  setSkill(key)
                  setAbility(skillLabels[key][1])
                }}
              >
                {Object.entries(skillLabels).map(([key, [label]]) => (
                  <option key={key} value={key}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label>
            Caractéristique{' '}
            <select
              value={ability}
              onChange={(event) => setAbility(event.target.value as Ability)}
            >
              {Object.entries(abilityLabels).map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          <label>
            Difficulté{' '}
            <select
              value={difficulty}
              onChange={(event) => {
                const next = Number(event.target.value)
                setDifficulty(next)
                if (next !== 0) setDc(next)
              }}
            >
              {labels.map((label, index) => (
                <option key={label} value={5 + 5 * index}>
                  {label}
                </option>
              ))}
              <option value={0}>DD précis</option>
            </select>
          </label>
          {difficulty === 0 && (
            <label>
              DD{' '}
              <input
                type="number"
                min={1}
                max={65535}
                value={dc}
                onChange={(event) => setDc(Number(event.target.value))}
                required
              />
            </label>
          )}
          <label>
            Ajustement fixe{' '}
            <input
              type="number"
              min={-32768}
              max={32767}
              name="adjustment"
              defaultValue={0}
              required
            />
          </label>
          {mode === 'tool' && (
            <>
              <label>
                <input name="tool" type="checkbox" /> Outil maîtrisé
              </label>
              <label>
                <input name="toolSkill" type="checkbox" /> Compétence applicable
              </label>
            </>
          )}
          <label>
            <input name="advantage" type="checkbox" /> Avantage
          </label>
          <label>
            <input name="disadvantage" type="checkbox" /> Désavantage
          </label>
          <label>
            <input name="variable" type="checkbox" /> Bonus physique encore
            inconnu
          </label>
          <label>
            <input name="conditional" type="checkbox" /> Distribution
            particulière (relance, minimum, etc.)
          </label>
        </div>
        <ul className="studio-list">
          {entries.map((entry, index) => (
            <li key={entry.id} className="combat-actions">
              <label>
                <input
                  name={'include-' + entry.id}
                  type="checkbox"
                  defaultChecked={index === 0}
                />{' '}
                {entry.name}
              </label>
              <label>
                Épuisement{' '}
                <input
                  name={'exhaustion-' + entry.id}
                  type="number"
                  min={0}
                  max={5}
                  defaultValue={entry.profile.vitality?.exhaustion ?? 0}
                />
              </label>
              <label>
                d20 physique{' '}
                <input
                  name={'roll-' + entry.id}
                  type="number"
                  min={1}
                  max={20}
                />
              </label>
              <label>
                Bonus physique fixe{' '}
                <input
                  name={'bonus-' + entry.id}
                  type="number"
                  min={-32768}
                  max={32767}
                />
              </label>
            </li>
          ))}
        </ul>
        <button disabled={busy}>Calculer le seuil</button>
      </form>
      <ul className="studio-list" aria-live="polite">
        {results.map(({ entry, result, error }) => (
          <li key={entry.id}>
            <strong>
              {entry.name} ·{' '}
              {result
                ? result.threshold > 20
                  ? 'DD hors de portée'
                  : result.threshold <= 1
                    ? 'DD atteint sur chaque face'
                    : result.threshold + '+'
                : 'Valeurs manquantes'}
            </strong>
            {result && (
              <span>
                DD {dc} · Caractéristique {result.abilityModifier} · Bonus de
                fiche ou maîtrise {result.trainingBonus} · Ajustement{' '}
                {result.adjustment} · Épuisement {result.exhaustionPenalty} ·
                Total {result.total} ·{' '}
                {result.probability == null
                  ? 'Résultat conditionnel aux bonus ou effets saisis'
                  : (result.probability * 100).toLocaleString('fr-FR', {
                      maximumFractionDigits: 2,
                    }) + ' %'}
              </span>
            )}
            {result?.finalResult != null && (
              <span>
                Résultat {result.finalResult} ·{' '}
                {result.success ? 'DD atteint' : 'DD non atteint'}
              </span>
            )}
            {error && <span role="alert">{error}</span>}
          </li>
        ))}
      </ul>
    </details>
  )
}
