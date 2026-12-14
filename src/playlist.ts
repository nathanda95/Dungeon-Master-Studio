export type PlaylistMode =
  'sequential' | 'repeat_all' | 'repeat_one' | 'shuffle'

export function playlistOrder(
  count: number,
  mode: PlaylistMode,
  random = Math.random,
) {
  const order = Array.from({ length: count }, (_, index) => index)
  if (mode === 'shuffle') {
    for (let index = order.length - 1; index > 0; index--) {
      const other = Math.floor(random() * (index + 1))
      ;[order[index], order[other]] = [order[other], order[index]]
    }
  }
  return order
}

export function nextPlaylistIndex(
  index: number,
  count: number,
  mode: PlaylistMode,
) {
  if (mode === 'repeat_one') return index
  if (index + 1 < count) return index + 1
  return mode === 'repeat_all' ? 0 : undefined
}
