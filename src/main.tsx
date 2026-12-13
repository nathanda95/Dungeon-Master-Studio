import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { Welcome } from './Welcome'
import './styles.css'

const container = document.getElementById('root')

if (!container) {
  throw new Error(
    'Le point de montage de Dungeon Master Studio est introuvable.',
  )
}

createRoot(container).render(
  <StrictMode>
    <Welcome />
  </StrictMode>,
)
