import { useEffect, useState } from 'react'
import { command, errorMessage } from './desktop'

export type Entry = {
  id: string
  name: string
  kind: string
  page: number
  text: string
  classification: string | null
  challenge: string | null
  level: number | null
  school: string | null
  castingTime: string | null
  range: string | null
  components: string | null
  duration: string | null
  concentration: boolean | null
  ritual: boolean | null
}
const kinds = {
  creature: 'Créatures',
  spell: 'Sorts',
  equipment: 'Équipement',
  magicItem: 'Objets magiques',
  condition: 'États',
  rule: 'Règles',
  class: 'Classes',
  subclass: 'Sous-classes',
  species: 'Espèces',
  background: 'Historiques',
  feat: 'Dons',
}

export function Compendium({ onCopy }: { onCopy?: (entry: Entry) => void }) {
  const [query, setQuery] = useState('')
  const [kind, setKind] = useState('')
  const [challenge, setChallenge] = useState('')
  const [level, setLevel] = useState('')
  const [detail, setDetail] = useState('')
  const [offset, setOffset] = useState(0)
  const [entries, setEntries] = useState<Entry[]>([])
  const [error, setError] = useState('')
  useEffect(() => {
    let current = true
    const search = query
      .normalize('NFKD')
      .replace(/\p{M}/gu, '')
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-|-$/g, '')
    void command<Entry[]>('compendium_search', {
      query: {
        search,
        detail,
        kind: kind || null,
        challenge: kind === 'creature' ? challenge || null : null,
        level: kind === 'spell' && level !== '' ? Number(level) : null,
        offset,
      },
    })
      .then((items) => {
        if (current) {
          setEntries(items)
          setError('')
        }
      })
      .catch((cause: unknown) => {
        if (current) setError(errorMessage(cause))
      })
    return () => {
      current = false
    }
  }, [query, detail, kind, challenge, level, offset])
  return (
    <section className="card studio-card">
      <h2>Compendium français</h2>
      <p>
        Cette œuvre inclut du matériel issu du System Reference Document 5.2.1
        (« SRD 5.2.1 ») de Wizards of the Coast LLC, disponible à l’adresse
        https://www.dndbeyond.com/srd. Le SRD 5.2.1 est régi par la Licence
        Creative Commons Attribution 4.0 International, disponible à l’adresse
        https://creativecommons.org/licenses/by/4.0/legalcode.
      </p>
      <p>Source française. Mise en forme extraite du PDF.</p>
      <div className="combat-actions">
        <label>
          Rechercher{' '}
          <input
            type="search"
            maxLength={120}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value)
              setOffset(0)
            }}
          />
        </label>
        <label>
          Catégorie{' '}
          <select
            value={kind}
            onChange={(event) => {
              setKind(event.target.value)
              setOffset(0)
            }}
          >
            <option value="">Toutes</option>
            {Object.entries(kinds).map(([key, label]) => (
              <option key={key} value={key}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label>
          Texte du profil{' '}
          <input
            type="search"
            maxLength={120}
            value={detail}
            onChange={(event) => {
              setDetail(event.target.value)
              setOffset(0)
            }}
          />
        </label>
        {kind === 'creature' && (
          <label>
            FP{' '}
            <input
              value={challenge}
              onChange={(event) => {
                setChallenge(event.target.value)
                setOffset(0)
              }}
            />
          </label>
        )}
        {kind === 'spell' && (
          <label>
            Niveau{' '}
            <select
              value={level}
              onChange={(event) => {
                setLevel(event.target.value)
                setOffset(0)
              }}
            >
              <option value="">Tous</option>
              {Array.from({ length: 10 }, (_, index) => (
                <option key={index}>{index}</option>
              ))}
            </select>
          </label>
        )}
      </div>
      {error && <p role="alert">{error}</p>}
      <ul className="studio-list">
        {entries.map((entry) => (
          <li key={entry.id}>
            <details>
              <summary>
                {entry.name} · p. {entry.page}
                {entry.challenge ? ' · FP ' + entry.challenge : ''}
              </summary>
              <p className="dnd-reference-text">{entry.text}</p>
              {onCopy && (
                <button type="button" onClick={() => onCopy(entry)}>
                  Copier sur le brouillon de fiche
                </button>
              )}
            </details>
          </li>
        ))}
      </ul>
      <div className="combat-actions">
        <button disabled={offset === 0} onClick={() => setOffset(offset - 30)}>
          Précédent
        </button>
        <button
          disabled={entries.length < 30}
          onClick={() => setOffset(offset + 30)}
        >
          Suivant
        </button>
      </div>
    </section>
  )
}
