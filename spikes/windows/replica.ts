export type Frame = { streamId: number; revision: number; value: number }
export type Observation =
  'applied' | 'snapshot' | 'duplicate' | 'gap' | 'private'

export class Replica {
  private current?: Frame
  private pending: Frame[] = []
  private busy = false
  private overflow = false

  constructor(
    private readonly snapshot: (attach: boolean) => Promise<Frame>,
    private readonly observe: (frame: Frame, kind: Observation) => void,
  ) {}

  async attach() {
    this.busy = true
    try {
      await this.refresh(true)
    } finally {
      this.busy = false
    }
    await this.drain()
  }

  async receive(frame: Frame) {
    if (this.pending.length === 256) {
      this.pending = []
      this.overflow = true
    }
    this.pending.push(frame)
    await this.drain()
  }

  private async refresh(attach: boolean) {
    this.current = await this.snapshot(attach)
    this.observe(this.current, 'snapshot')
  }

  private async drain() {
    if (this.busy || !this.current) return
    this.busy = true
    try {
      while (this.overflow || this.pending.length) {
        if (this.overflow) {
          this.overflow = false
          await this.refresh(false)
        }
        const frame = this.pending.shift()
        if (!frame || frame.streamId !== this.current.streamId) continue
        if (frame.revision <= this.current.revision) {
          this.observe(frame, 'duplicate')
        } else if (frame.revision !== this.current.revision + 1) {
          this.observe(frame, 'gap')
          await this.refresh(false)
        } else {
          this.current = frame
          this.observe(frame, 'applied')
        }
      }
    } finally {
      this.busy = false
    }
  }
}
