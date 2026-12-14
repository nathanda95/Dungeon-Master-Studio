import type { Entrance, PublicReveal } from './reveal-layout'
export type Snapshot = {
  streamId: number
  revision: number
  black: boolean
  imageMime: string | null
  imageToken: string | null
  reveals?: PublicReveal[]
  title?: { text: string } | null
  entrance?: Entrance
  frozen?: boolean
  sceneFade?: boolean
  map?: MapView | null
  mapVersion?: number
  combat?: {
    round: number | null
    actors: { name: string; active: boolean; conditions: string[] }[]
  } | null
}

function newer(value: Snapshot, than: Snapshot) {
  return (
    value.streamId > than.streamId ||
    (value.streamId === than.streamId && value.revision > than.revision)
  )
}

export class ProjectionSync {
  private current?: Snapshot
  private buffered?: Snapshot
  private loading = false

  constructor(
    private readonly snapshot: () => Promise<Snapshot>,
    private readonly paint: (snapshot: Snapshot) => void,
    private readonly neutral: () => void,
  ) {}

  async attach() {
    if (this.loading) return
    this.loading = true
    try {
      // Deltas replace the whole public descriptor. Keep the newest while an
      // authoritative snapshot is in flight.
      this.apply(await this.snapshot())
      const recent = this.buffered
      this.buffered = undefined
      if (recent)
        this.apply({ ...recent, entrance: undefined, sceneFade: false })
    } catch {
      this.neutral()
    } finally {
      this.loading = false
    }
  }

  async receive(frame: Snapshot) {
    if (this.current && !newer(frame, this.current)) return
    if (this.loading) {
      if (!this.buffered || newer(frame, this.buffered)) this.buffered = frame
      return
    }
    if (
      !this.current ||
      frame.streamId !== this.current.streamId ||
      frame.revision !== this.current.revision + 1
    ) {
      this.neutral()
      this.buffered = frame
      await this.attach()
    } else {
      this.apply(frame)
    }
  }

  security(frame: Snapshot) {
    if (frame.black) this.apply(frame)
  }

  private apply(frame: Snapshot) {
    if (this.current && !newer(frame, this.current)) return
    this.current = frame
    this.paint(frame)
  }
}
import type { MapView } from './map-geometry'
