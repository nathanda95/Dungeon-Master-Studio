import { expect, test } from 'vitest'
import { transform, zoomAt } from '../src/map-geometry'

test.each([1024, 4096, 8192])(
  'réversibilité et zoom ancré sur une carte %i',
  (width) => {
    const map = { width, height: width / 2 }
    const canvas = { width: 1280, height: 720 }
    const camera = {
      centerX: width / 2,
      centerY: width / 4,
      zoom: 2,
      rotationDeg: 31,
    }
    const point: [number, number] = [width * 0.53, width * 0.27]
    const normal = transform(camera, map, canvas)
    const anchor = normal.toScreen(point)
    const recovered = normal.toMap(anchor)
    expect(recovered[0]).toBeCloseTo(point[0])
    expect(recovered[1]).toBeCloseTo(point[1])
    const next = zoomAt(camera, 3, anchor, map, canvas)
    const resized = transform(next, map, canvas).toScreen(point)
    expect(resized[0]).toBeCloseTo(anchor[0])
    expect(resized[1]).toBeCloseTo(anchor[1])
  },
)
