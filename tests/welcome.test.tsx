import { renderToStaticMarkup } from 'react-dom/server'
import { expect, test } from 'vitest'
import { Welcome } from '../src/Welcome'

test('l’accueil MJ présente un titre français et identifié', () => {
  const html = renderToStaticMarkup(<Welcome />)

  expect(html).toContain('aria-labelledby="welcome-title"')
  expect(html).toContain('<h1 id="welcome-title">Bienvenue, maître du jeu</h1>')
})
