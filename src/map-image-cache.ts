const entries = new Map<string, HTMLImageElement>()
const budget = 8_388_608

function pixels(image: HTMLImageElement) {
  return image.naturalWidth * image.naturalHeight
}

export async function decodeMap(assetId: string, url: string) {
  const cached = entries.get(assetId)
  if (cached) {
    entries.delete(assetId)
    entries.set(assetId, cached)
    return cached
  }
  const image = new Image()
  image.src = url
  await image.decode()
  const size = pixels(image)
  if (size <= budget) {
    let remaining = Array.from(entries.values(), pixels).reduce(
      (total, area) => total + area,
      0,
    )
    for (const [id, entry] of entries) {
      if (remaining + size <= budget && entries.size < 2) break
      entries.delete(id)
      remaining -= pixels(entry)
    }
    entries.set(assetId, image)
  }
  return image
}
