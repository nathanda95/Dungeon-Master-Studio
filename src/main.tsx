import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@fontsource/inter/latin-400.css'
import '@fontsource/inter/latin-600.css'
import '@fontsource/cinzel/latin-600.css'
import '@fontsource/jetbrains-mono/latin-400.css'
import { GmShell } from './GmShell'
import './styles.css'

const container = document.getElementById('root')

if (!container) {
  throw new Error(
    'Le point de montage de Dungeon Master Studio est introuvable.',
  )
}

createRoot(container).render(
  <StrictMode>
    <GmShell />
  </StrictMode>,
)
