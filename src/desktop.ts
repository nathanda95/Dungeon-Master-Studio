import { invoke, isTauri } from '@tauri-apps/api/core'

export { isTauri }
export const command = invoke

export type PlayerState = { black: boolean }
export type DesktopError = { code: string; message: string }

export function errorMessage(error: unknown) {
  if (typeof error === 'object' && error && 'message' in error) {
    return String(error.message)
  }
  return String(error)
}

export function needsConfirmation(error: unknown) {
  return (
    typeof error === 'object' &&
    error &&
    'code' in error &&
    error.code === 'confirmationRequired'
  )
}
