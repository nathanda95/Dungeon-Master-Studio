import { AudioLines, Map, PanelRight, Radio } from 'lucide-react'
import { Control, Disclosure } from './obsidian'
import { useEffect, useState } from 'react'
import { Soundboard, useAudioAssets, type Collection } from './AudioStudio'
import { command, errorMessage, isTauri } from './desktop'
import type { GmAudio } from './gm-audio'
import { Jukebox } from './Jukebox'
import type { NoteAutosave } from './note-autosave'
import { RevealStudio } from './RevealStudio'
import { ProjectionStage } from './ProjectionStage'

const contextSections = ['Carte', 'Combat', 'Révélations', 'Notes', 'Public']
const audioChannels = ['Musique', 'Ambiance', 'Environnement', 'Effets rapides']

function RegieAudio({ audio }: { audio: GmAudio }) {
  const [scope, setScope] = useState<{
    campaign: string | null
    preparedPreset: string | null
  }>()
  const [error, setError] = useState('')
  const { assets } = useAudioAssets()
  useEffect(() => {
    let current = true
    const refresh = () => {
      void command<typeof scope>('gm_projection')
        .then((result) => {
          if (current) setScope(result)
        })
        .catch((cause: unknown) => {
          if (current) setError(errorMessage(cause))
        })
    }
    refresh()
    const timer = window.setInterval(refresh, 1200)
    return () => {
      current = false
      window.clearInterval(timer)
    }
  }, [])
  return (
    <>
      <Jukebox engine={audio} />
      {error && <p role="alert">{error}</p>}
      {scope?.campaign && (
        <Soundboard
          key={scope.campaign}
          campaign={scope.campaign}
          audio={audio}
        />
      )}
      {scope?.preparedPreset && (
        <button
          onClick={() => {
            void command<Collection[]>('audio_collections', {
              campaign: scope.campaign,
              preset: true,
            })
              .then((items) => {
                const preset = items.find(
                  (item) => item.id === scope.preparedPreset,
                )
                if (!preset) throw Error('Preset introuvable.')
                return audio.applyPreset(
                  preset.tracks.map((track) => ({
                    ...track,
                    mimeType: assets.find((asset) => asset.id === track.assetId)
                      ?.mimeType,
                  })),
                )
              })
              .catch((cause: unknown) => setError(errorMessage(cause)))
          }}
        >
          Appliquer l’ambiance de la scène préparée
        </button>
      )}
    </>
  )
}

export function Regie({
  audio,
  autosave,
}: {
  audio: GmAudio
  autosave: NoteAutosave
}) {
  return (
    <div className="regie">
      <div className="regie-body">
        {isTauri() ? (
          <ProjectionStage autosave={autosave} />
        ) : (
          <>
            <section className="scenes" aria-labelledby="titre-scenes">
              <h2 id="titre-scenes">Scènes</h2>
              <p>La préparation est indisponible.</p>
            </section>

            <section className="stage" aria-labelledby="titre-espace-mj">
              <header className="stage-bar">
                <h1 id="titre-espace-mj">Régie MJ</h1>
                <Control disabled icon={Radio}>
                  Diffuser
                </Control>
              </header>
              <div className="stage-viewport">
                <div className="map-empty">
                  <Map size={32} aria-hidden="true" />
                  <p>Aucune carte affichée</p>
                </div>
              </div>
              <footer className="stage-footer">Vue privée MJ</footer>
            </section>
          </>
        )}

        <Disclosure
          title="Panneau contextuel"
          icon={PanelRight}
          className="context"
        >
          <ul className="context-list">
            {contextSections
              .filter(
                (label) =>
                  !isTauri() || !['Notes', 'Révélations'].includes(label),
              )
              .map((label) => (
                <li key={label}>
                  <span>{label}</span>
                  <span>Indisponible</span>
                </li>
              ))}
          </ul>
          {isTauri() && <RevealStudio audio={audio} compact />}
        </Disclosure>
      </div>

      <Disclosure title="Audio et effets" icon={AudioLines} className="audio">
        {isTauri() ? (
          <RegieAudio audio={audio} />
        ) : (
          <>
            <ul className="audio-channels" aria-label="Canaux audio">
              {audioChannels.map((label) => (
                <li key={label}>{label}</li>
              ))}
            </ul>
            <p>Lecture et mixage indisponibles.</p>
          </>
        )}
      </Disclosure>
    </div>
  )
}
