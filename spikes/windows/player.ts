import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Replica, type Frame } from './replica'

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

async function connect() {
  let latest: Frame | undefined
  const replica = new Replica(
    (attach) => invoke('ipc_snapshot', { attach }),
    (frame, kind) => {
      if (kind === 'snapshot' || kind === 'applied') latest = frame
      void invoke('ipc_observe', { ...frame, kind }).catch(console.error)
    },
  )
  await listen<Frame>('dms005-public', ({ payload }) => {
    if (Object.keys(payload).sort().join(',') !== 'revision,streamId,value') {
      if (latest)
        void invoke('ipc_observe', { ...latest, kind: 'private' }).catch(
          console.error,
        )
      return
    }
    void replica.receive(payload).catch(console.error)
  })
  await replica.attach()
}

if ('__DMS_IPC_SPIKE__' in globalThis) void connect().catch(console.error)
