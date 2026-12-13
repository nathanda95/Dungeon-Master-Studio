import { useEffect, useRef, useState } from 'react'
import { command, errorMessage } from './desktop'
import { Control } from './obsidian'

type Asset = { id: string; name: string; mimeType: string; byteSize: number }
type Outcome = { name: string; error: string | null }

export function Library() {
  const [assets, setAssets] = useState<Asset[]>([])
  const [outcomes, setOutcomes] = useState<Outcome[]>([])
  const [preview, setPreview] = useState<{ asset: Asset; url: string }>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const version = useRef(0)

  useEffect(() => {
    let active = true
    async function refresh(initial = false) {
      try {
        const dropped = await command<Outcome[]>('drop_report')
        if (!active || (!initial && !dropped.length)) return
        if (dropped.length) setOutcomes(dropped)
        const items = await command<Asset[]>('assets')
        if (active) setAssets(items)
      } catch (error) {
        if (active) setError(errorMessage(error))
      }
    }
    void refresh(true)
    const timer = window.setInterval(() => void refresh(), 1200)
    return () => {
      active = false
      version.current++
      window.clearInterval(timer)
    }
  }, [])

  useEffect(
    () => () => {
      if (preview) URL.revokeObjectURL(preview.url)
    },
    [preview],
  )

  async function mutate(operation: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await operation()
      setAssets(await command<Asset[]>('assets'))
    } catch (error) {
      setError(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  async function show(asset: Asset) {
    const request = ++version.current
    setError('')
    setPreview(undefined)
    try {
      const buffer = await command<ArrayBuffer>('preview_asset', {
        id: asset.id,
      })
      if (request === version.current) {
        setPreview({
          asset,
          url: URL.createObjectURL(
            new Blob([buffer], { type: asset.mimeType }),
          ),
        })
      }
    } catch (error) {
      if (request === version.current) setError(errorMessage(error))
    }
  }

  return (
    <div className="dashboard">
      <header className="page-heading">
        <h1 id="titre-espace-mj">Bibliothèque</h1>
        <p>
          Importer des images ou des sons depuis un fichier ou par
          glisser-déposer.
        </p>
      </header>
      <section className="card studio-card">
        <Control
          disabled={busy}
          onClick={() =>
            void mutate(async () => {
              setOutcomes(await command<Outcome[]>('import_assets'))
            })
          }
        >
          Importer des fichiers
        </Control>
        {error && <p role="alert">{error}</p>}
        <ul className="studio-list" aria-label="Résultats d’import">
          {outcomes.map((item, index) => (
            <li key={index}>
              {item.name} · {item.error ?? 'Importé'}
            </li>
          ))}
        </ul>
        <ul className="studio-list" aria-label="Médias disponibles">
          {assets.map((asset) => (
            <li key={asset.id}>
              <strong>{asset.name}</strong>
              <span>
                {asset.mimeType} · {Math.ceil(asset.byteSize / 1024)} Kio
              </span>
              <div className="studio-actions">
                <Control onClick={() => void show(asset)}>Aperçu</Control>
                <Control
                  disabled={busy}
                  onClick={() => {
                    if (
                      window.confirm(
                        'Supprimer cette ressource de la bibliothèque ?',
                      )
                    ) {
                      if (preview?.asset.id === asset.id) setPreview(undefined)
                      void mutate(() =>
                        command('delete_asset', {
                          id: asset.id,
                          confirmed: true,
                        }),
                      )
                    }
                  }}
                >
                  Supprimer
                </Control>
              </div>
            </li>
          ))}
        </ul>
        {preview &&
          (preview.asset.mimeType.startsWith('image/') ? (
            <img
              className="studio-preview"
              src={preview.url}
              alt={preview.asset.name}
              onError={() =>
                setError('L’aperçu de cette image est indisponible.')
              }
            />
          ) : (
            <audio
              src={preview.url}
              controls
              onError={() =>
                setError('Ce format audio ne peut pas être lu par la WebView.')
              }
            />
          ))}
      </section>
    </div>
  )
}
