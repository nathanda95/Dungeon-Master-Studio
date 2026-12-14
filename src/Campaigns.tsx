import { useEffect, useState, type FormEvent } from 'react'
import { command, errorMessage, needsConfirmation } from './desktop'
import { Control } from './obsidian'

type Campaign = {
  rulesetName?: string | null
  rulesetVersion?: string | null
  id: string
  name: string
  description: string
  archived: boolean
}
type Session = {
  id: string
  title: string
  description: string
  status: SessionStatus
}
type SessionStatus =
  'draft' | 'ready' | 'running' | 'suspended' | 'finished' | 'archived'
type Entry = { id?: string; name: string; description: string }
const empty: Entry = { name: '', description: '' }
const sessionLabels: Record<SessionStatus, string> = {
  draft: 'Brouillon',
  ready: 'Prête',
  running: 'En cours',
  suspended: 'Suspendue',
  finished: 'Terminée',
  archived: 'Archivée',
}
const actions: Record<SessionStatus, [SessionStatus, string][]> = {
  draft: [['ready', 'Marquer prête']],
  ready: [['running', 'Lancer en privé']],
  running: [
    ['suspended', 'Suspendre'],
    ['finished', 'Clôturer'],
  ],
  suspended: [
    ['running', 'Reprendre en privé'],
    ['finished', 'Clôturer'],
  ],
  finished: [
    ['running', 'Rouvrir en privé'],
    ['archived', 'Archiver'],
  ],
  archived: [],
}

function Editor({
  value,
  label,
  onChange,
  onSave,
}: {
  value: Entry
  label: string
  onChange: (entry: Entry) => void
  onSave: (event: FormEvent<HTMLFormElement>) => void
}) {
  return (
    <form className="studio-form" onSubmit={onSave}>
      <label>
        {label}
        <input
          required
          maxLength={120}
          value={value.name}
          onChange={(event) => onChange({ ...value, name: event.target.value })}
        />
      </label>
      <label>
        Description
        <textarea
          maxLength={4000}
          value={value.description}
          onChange={(event) =>
            onChange({ ...value, description: event.target.value })
          }
        />
      </label>
      <button className="control control--primary" type="submit">
        {value.id ? 'Enregistrer' : 'Créer'}
      </button>
      {value.id && <Control onClick={() => onChange(empty)}>Annuler</Control>}
    </form>
  )
}

export function Campaigns() {
  const [campaigns, setCampaigns] = useState<Campaign[]>([])
  const [selected, setSelected] = useState('')
  const [entry, setEntry] = useState(empty)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const active = campaigns.find(
    (campaign) => campaign.id === selected && !campaign.archived,
  )

  async function load() {
    setCampaigns(await command<Campaign[]>('campaigns'))
  }

  useEffect(() => {
    void load()
      .catch((error: unknown) => setError(errorMessage(error)))
      .finally(() => setLoading(false))
  }, [])

  async function mutate(operation: () => Promise<unknown>) {
    setError('')
    setLoading(true)
    try {
      await operation()
      await load()
    } catch (error) {
      setError(errorMessage(error))
    } finally {
      setLoading(false)
    }
  }

  function choose(id: string) {
    void mutate(async () => {
      try {
        await command('select_campaign', { id, confirmed: false })
      } catch (error) {
        if (!needsConfirmation(error)) throw error
        if (!window.confirm(errorMessage(error))) return
        await command('select_campaign', { id, confirmed: true })
      }
      setSelected(id)
    })
  }

  return (
    <section className="card studio-card" aria-label="Campagnes">
      <h2>Campagnes</h2>
      {error && <p role="alert">{error}</p>}
      <fieldset disabled={loading} className="studio-fields">
        <Editor
          value={entry}
          label="Nom de la campagne"
          onChange={setEntry}
          onSave={(event) => {
            event.preventDefault()
            void mutate(async () => {
              await command('save_campaign', { entry })
              setEntry(empty)
            })
          }}
        />
        <ul className="studio-list">
          {campaigns.map((campaign) => (
            <li key={campaign.id}>
              <strong>{campaign.name}</strong>
              <span>
                {campaign.rulesetName
                  ? [campaign.rulesetName, campaign.rulesetVersion]
                      .filter(Boolean)
                      .join(' · ')
                  : 'Référentiel non renseigné'}
              </span>
              {campaign.archived && <span>Archivée</span>}
              <div className="studio-actions">
                {!campaign.archived && (
                  <>
                    <Control
                      aria-pressed={selected === campaign.id}
                      onClick={() => choose(campaign.id)}
                    >
                      Sélectionner
                    </Control>
                    <Control
                      onClick={() =>
                        setEntry({
                          id: campaign.id,
                          name: campaign.name,
                          description: campaign.description,
                        })
                      }
                    >
                      Modifier
                    </Control>
                  </>
                )}
                <Control
                  onClick={() => {
                    if (
                      !campaign.archived &&
                      !window.confirm('Archiver cette campagne ?')
                    )
                      return
                    void mutate(() =>
                      command('archive_campaign', {
                        id: campaign.id,
                        archived: !campaign.archived,
                      }),
                    )
                  }}
                >
                  {campaign.archived ? 'Restaurer' : 'Archiver'}
                </Control>
                {campaign.archived && (
                  <Control
                    onClick={() => {
                      if (
                        window.confirm(
                          'Supprimer définitivement cette campagne archivée ?',
                        )
                      ) {
                        void mutate(() =>
                          command('delete_campaign', {
                            id: campaign.id,
                            confirmed: true,
                          }),
                        )
                      }
                    }}
                  >
                    Supprimer
                  </Control>
                )}
              </div>
            </li>
          ))}
        </ul>
      </fieldset>
      {active && <Sessions key={active.id} campaign={active} />}
    </section>
  )
}

function Sessions({ campaign }: { campaign: Campaign }) {
  const [sessions, setSessions] = useState<Session[]>([])
  const [entry, setEntry] = useState(empty)
  const [busy, setBusy] = useState(true)
  const [error, setError] = useState('')
  const campaignId = campaign.id

  useEffect(() => {
    let active = true
    void command<Session[]>('sessions', { campaignId })
      .then((items) => {
        if (active) setSessions(items)
      })
      .catch((error: unknown) => {
        if (active) setError(errorMessage(error))
      })
      .finally(() => {
        if (active) setBusy(false)
      })
    return () => {
      active = false
    }
  }, [campaignId])

  async function mutate(operation: () => Promise<unknown>) {
    setBusy(true)
    setError('')
    try {
      await operation()
      setSessions(await command<Session[]>('sessions', { campaignId }))
    } catch (error) {
      setError(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="studio-section" aria-label="Sessions">
      <h3>Sessions de {campaign.name}</h3>
      <p>Les sessions démarrent en privé.</p>
      {error && <p role="alert">{error}</p>}
      <fieldset disabled={busy} className="studio-fields">
        <Editor
          value={entry}
          label="Titre de la session"
          onChange={setEntry}
          onSave={(event) => {
            event.preventDefault()
            void mutate(async () => {
              await command('save_session', { campaignId, entry })
              setEntry(empty)
            })
          }}
        />
        <ul className="studio-list">
          {sessions.map((session) => (
            <li key={session.id}>
              <strong>{session.title}</strong>
              <span>{sessionLabels[session.status]}</span>
              <div className="studio-actions">
                {(['draft', 'ready', 'suspended'] as SessionStatus[]).includes(
                  session.status,
                ) && (
                  <Control
                    onClick={() =>
                      setEntry({
                        id: session.id,
                        name: session.title,
                        description: session.description,
                      })
                    }
                  >
                    Modifier
                  </Control>
                )}
                {actions[session.status].map(([status, name]) => (
                  <Control
                    key={status}
                    onClick={() => {
                      const reopen =
                        session.status === 'finished' && status === 'running'
                      if (
                        reopen &&
                        !window.confirm(
                          'Rouvrir cette session terminée en privé ?',
                        )
                      )
                        return
                      void mutate(() =>
                        command('set_session_status', {
                          campaignId,
                          id: session.id,
                          status,
                          confirmed: reopen,
                        }),
                      )
                    }}
                  >
                    {name}
                  </Control>
                ))}
              </div>
            </li>
          ))}
        </ul>
      </fieldset>
    </section>
  )
}
