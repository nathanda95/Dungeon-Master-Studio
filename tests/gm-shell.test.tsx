// @vitest-environment jsdom

import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from '@testing-library/react'
import { afterEach, expect, test } from 'vitest'
import { GmShell } from '../src/GmShell'

afterEach(cleanup)

test('l’accueil et la régie sont accessibles depuis la navigation MJ', () => {
  render(<GmShell />)
  const nav = screen.getByRole('navigation', { name: 'Navigation MJ' })
  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe(
    'Tableau de bord',
  )
  expect(screen.getByText('Bienvenue, maître du jeu.')).toBeTruthy()
  expect(
    within(nav)
      .getByRole('button', { name: 'Accueil' })
      .getAttribute('aria-current'),
  ).toBe('page')

  fireEvent.click(screen.getByRole('button', { name: 'Ouvrir la régie' }))
  const workspace = screen.getByRole('main', { name: 'Régie MJ' })
  expect(document.activeElement).toBe(workspace)
  expect(
    within(nav)
      .getByRole('button', { name: 'Régie MJ' })
      .getAttribute('aria-current'),
  ).toBe('page')

  fireEvent.click(within(nav).getByRole('button', { name: 'Accueil' }))
  expect(screen.getByRole('main', { name: 'Tableau de bord' })).toBe(workspace)
})

test('les deux zones de régie se rétractent indépendamment', () => {
  render(<GmShell />)
  fireEvent.click(screen.getByRole('button', { name: 'Ouvrir la régie' }))
  const context = screen.getByRole('button', { name: 'Panneau contextuel' })
  const audio = screen.getByRole('button', { name: 'Audio et effets' })
  const panes = [context, audio].map((button) => {
    const pane = document.getElementById(
      button.getAttribute('aria-controls') ?? '',
    )
    expect(pane).toBeInstanceOf(HTMLElement)
    return pane
  })

  fireEvent.click(context)
  expect(context.getAttribute('aria-expanded')).toBe('false')
  expect(panes[0]?.hidden).toBe(true)
  expect(audio.getAttribute('aria-expanded')).toBe('true')

  fireEvent.click(audio)
  expect(audio.getAttribute('aria-expanded')).toBe('false')
  expect(panes[1]?.hidden).toBe(true)

  fireEvent.click(context)
  expect(context.getAttribute('aria-expanded')).toBe('true')
  expect(panes[0]?.hidden).toBe(false)
  expect(audio.getAttribute('aria-expanded')).toBe('false')
})

test('les fonctionnalités futures sont signalées et leurs commandes désactivées', () => {
  render(<GmShell />)
  fireEvent.click(screen.getByRole('button', { name: 'Ouvrir la régie' }))
  const nav = screen.getByRole('navigation', { name: 'Navigation MJ' })
  const unavailable = [
    ...within(nav)
      .getAllByRole<HTMLButtonElement>('button', { current: false })
      .filter((button) => button.textContent !== 'Accueil'),
    ...['Diffuser', 'Geler', 'Écran noir'].map((name) =>
      screen.getByRole<HTMLButtonElement>('button', { name }),
    ),
  ]
  expect(unavailable).toHaveLength(10)
  expect(unavailable.every((button) => button.disabled)).toBe(true)
  expect(screen.getByText('Diffusion indisponible')).toBeTruthy()
  expect(screen.getByText('Lecture et mixage indisponibles.')).toBeTruthy()
})
