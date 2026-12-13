export type Reveal = {
  id: number
  x: number
  y: number
  rotation: number
  width: number
}

export class RevealState {
  private seen = new Set<number>()
  items: Reveal[] = []

  apply(eventId: number, items: Reveal[]) {
    if (this.seen.has(eventId)) return false
    this.seen.add(eventId)
    this.items = items
    return true
  }

  snapshot(items: Reveal[]) {
    this.items = items
  }
}
