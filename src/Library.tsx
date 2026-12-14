import { useEffect, useRef, useState } from 'react'
import { command, errorMessage } from './desktop'
import { categories, matchesSearch } from './library-search'
import { Control } from './obsidian'

type Folder = { id: string; name: string; parentId: string | null }
type Category = keyof typeof categories
type Asset = {
  id: string
  name: string
  mimeType: string
  byteSize: number
  folderId: string | null
  tags: string[]
  favorite: boolean
  categories: Category[]
}

function Thumbnail({ asset }: { asset: Asset }) {
  const frame = useRef<HTMLSpanElement>(null)
  const [url, setUrl] = useState('')
  useEffect(() => {
    const element = frame.current
    if (!element) return
    let alive = true
    let objectUrl = ''
    const observer = new IntersectionObserver((entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return
      observer.disconnect()
      void command<ArrayBuffer>('library_thumbnail', { id: asset.id })
        .then((buffer) => {
          if (!alive) return
          objectUrl = URL.createObjectURL(
            new Blob([buffer], { type: 'image/webp' }),
          )
          setUrl(objectUrl)
        })
        .catch(() => undefined)
    })
    observer.observe(element)
    return () => {
      alive = false
      observer.disconnect()
      if (objectUrl) URL.revokeObjectURL(objectUrl)
    }
  }, [asset.id])
  return (
    <span ref={frame} className="library-thumbnail">
      {url && <img src={url} alt="" />}
    </span>
  )
}
type Outcome = { name: string; error: string | null }

export function Library() {
  const [assets, setAssets] = useState<Asset[]>([])
  const [folders, setFolders] = useState<Folder[]>([])
  const [query, setQuery] = useState('')
  const [type, setType] = useState('')
  const [category, setCategory] = useState('')
  const [folder, setFolder] = useState('')
  const [favorites, setFavorites] = useState(false)
  const [editing, setEditing] = useState<string>()
  const [editingFolder, setEditingFolder] = useState('')
  const currentFolder = folders.find((item) => item.id === editingFolder)
  const visible = assets.filter(
    (asset) =>
      (!folder || (asset.folderId ?? 'root') === folder) &&
      (!type || asset.mimeType.startsWith(type)) &&
      (!category || asset.categories.includes(category as Category)) &&
      (!favorites || asset.favorite) &&
      matchesSearch(query, [
        asset.name,
        ...asset.tags,
        ...asset.categories.map((key) => categories[key]),
      ]),
  )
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
        const [items, tree] = await Promise.all([
          command<Asset[]>('library_entries'),
          command<Folder[]>('library_folders'),
        ])
        if (active) {
          setAssets(items)
          setFolders(tree)
        }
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
      const [items, tree] = await Promise.all([
        command<Asset[]>('library_entries'),
        command<Folder[]>('library_folders'),
      ])
      setAssets(items)
      setFolders(tree)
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
        <div className="combat-actions">
          <label>
            Rechercher{' '}
            <input
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
          </label>
          <label>
            Type{' '}
            <select
              value={type}
              onChange={(event) => setType(event.target.value)}
            >
              <option value="">Tous</option>
              <option value="image/">Images</option>
              <option value="audio/">Sons</option>
            </select>
          </label>
          <label>
            Catégorie{' '}
            <select
              value={category}
              onChange={(event) => setCategory(event.target.value)}
            >
              <option value="">Toutes</option>
              {Object.entries(categories).map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          <label>
            Dossier{' '}
            <select
              value={folder}
              onChange={(event) => setFolder(event.target.value)}
            >
              <option value="">Tous</option>
              <option value="root">Sans dossier</option>
              {folders.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            <input
              type="checkbox"
              checked={favorites}
              onChange={(event) => setFavorites(event.target.checked)}
            />{' '}
            Favoris
          </label>
        </div>
        <div className="combat-actions">
          <label>
            Organiser les dossiers{' '}
            <select
              value={editingFolder}
              onChange={(event) => setEditingFolder(event.target.value)}
            >
              <option value="">Nouveau dossier</option>
              {folders.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
          <form
            key={editingFolder}
            className="combat-actions"
            onSubmit={(event) => {
              event.preventDefault()
              const data = new FormData(event.currentTarget)
              void mutate(async () => {
                const id = await command<string>('library_save_folder', {
                  folder: editingFolder || null,
                  name: data.get('name'),
                  parent: data.get('parent') || null,
                })
                setEditingFolder(id)
              })
            }}
          >
            <label>
              Nom du dossier{' '}
              <input
                name="name"
                required
                maxLength={100}
                defaultValue={currentFolder?.name}
              />
            </label>
            <label>
              Dossier parent{' '}
              <select
                name="parent"
                defaultValue={currentFolder?.parentId ?? ''}
              >
                <option value="">Racine</option>
                {folders
                  .filter((item) => item.id !== editingFolder)
                  .map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name}
                    </option>
                  ))}
              </select>
            </label>
            <button disabled={busy}>Enregistrer le dossier</button>
            {editingFolder && (
              <button
                type="button"
                disabled={busy}
                onClick={() => {
                  if (!window.confirm('Supprimer ce dossier ?')) return
                  void mutate(async () => {
                    await command('library_remove_folder', {
                      id: editingFolder,
                    })
                    if (folder === editingFolder) setFolder('')
                    setEditingFolder('')
                  })
                }}
              >
                Supprimer le dossier
              </button>
            )}
          </form>
        </div>
        <ul className="studio-list" aria-label="Médias disponibles">
          {visible.map((asset) => (
            <li key={asset.id}>
              {asset.mimeType.startsWith('image/') && (
                <Thumbnail asset={asset} />
              )}
              <strong>
                {asset.favorite ? '★ ' : ''}
                {asset.name}
              </strong>
              <span>
                {asset.mimeType} · {Math.ceil(asset.byteSize / 1024)} Kio
              </span>
              <div className="studio-actions">
                <Control onClick={() => void show(asset)}>Aperçu</Control>
                <Control
                  onClick={() =>
                    setEditing(editing === asset.id ? undefined : asset.id)
                  }
                >
                  Organiser
                </Control>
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
              {editing === asset.id && (
                <form
                  className="combat-actions"
                  onSubmit={(event) => {
                    event.preventDefault()
                    const data = new FormData(event.currentTarget)
                    const tags = String(data.get('tags') ?? '')
                      .split(',')
                      .map((tag) => tag.trim())
                      .filter(Boolean)
                    void mutate(async () => {
                      await command('library_update', {
                        id: asset.id,
                        metadata: {
                          name: data.get('name'),
                          folderId: data.get('folder') || null,
                          favorite: data.has('favorite'),
                          categories: data.getAll('category'),
                          tags,
                        },
                      })
                      setEditing(undefined)
                    })
                  }}
                >
                  <label>
                    Nom{' '}
                    <input
                      name="name"
                      required
                      maxLength={255}
                      defaultValue={asset.name}
                    />
                  </label>
                  <label>
                    Dossier{' '}
                    <select name="folder" defaultValue={asset.folderId ?? ''}>
                      <option value="">Racine</option>
                      {folders.map((item) => (
                        <option key={item.id} value={item.id}>
                          {item.name}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label>
                    Étiquettes séparées par une virgule{' '}
                    <input name="tags" defaultValue={asset.tags.join(', ')} />
                  </label>
                  <label>
                    Catégories{' '}
                    <select
                      name="category"
                      multiple
                      defaultValue={asset.categories}
                    >
                      {Object.entries(categories).map(([id, label]) => (
                        <option key={id} value={id}>
                          {label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label>
                    <input
                      name="favorite"
                      type="checkbox"
                      defaultChecked={asset.favorite}
                    />{' '}
                    Favori
                  </label>
                  <button disabled={busy}>Enregistrer la ressource</button>
                </form>
              )}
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
