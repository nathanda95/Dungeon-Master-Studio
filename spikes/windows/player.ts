import { invoke } from '@tauri-apps/api/core'

async function reportAuthorization() {
  let result = 'unexpected_success'
  try {
    await invoke('spike_gm_probe')
  } catch (error) {
    result = String(error).includes('not allowed')
      ? 'acl_denied'
      : 'unexpected_error'
  }
  await invoke('spike_report_probe', { result })
}

void reportAuthorization().catch((error: unknown) => console.error(error))
