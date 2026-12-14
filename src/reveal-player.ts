import type { Entrance, PublicReveal } from './reveal-layout'
import { revealStyle } from './reveal-layout'

type Node = {
  card: HTMLElement
  visual: HTMLElement
  image: HTMLImageElement
  caption: HTMLElement
  url?: string
  anim?: Animation
  entrance?: Entrance
}

export class RevealPlayer {
  private nodes = new Map<string, Node>()
  private playback = new Set<string>()

  constructor(
    private readonly host: HTMLElement,
    private readonly title: HTMLElement,
    private readonly load: (id: string) => Promise<ArrayBuffer>,
    private readonly reduced = () =>
      window.matchMedia('(prefers-reduced-motion: reduce)').matches,
  ) {}

  clear() {
    this.render([], null, false)
  }

  render(
    items: PublicReveal[],
    title: string | null,
    frozen: boolean,
    entrance?: Entrance,
  ) {
    const wanted = new Set(items.map(({ id }) => id))
    for (const [id, node] of this.nodes) {
      if (wanted.has(id)) {
        if (frozen) {
          node.entrance = undefined
          node.anim?.cancel()
        }
        continue
      }
      node.anim?.cancel()
      if (node.url) URL.revokeObjectURL(node.url)
      node.card.remove()
      this.nodes.delete(id)
    }
    this.title.textContent = title
    this.title.hidden = !title
    this.host.hidden = items.length === 0
    for (const item of items) {
      let node = this.nodes.get(item.id)
      if (!node) {
        const card = document.createElement('figure')
        card.className = 'reveal-card'
        const visual = document.createElement('div')
        visual.className = 'reveal-visual'
        const image = document.createElement('img')
        const caption = document.createElement('figcaption')
        visual.append(image, caption)
        card.append(visual)
        node = { card, visual, image, caption }
        if (
          !frozen &&
          entrance?.id === item.id &&
          !this.playback.has(item.id)
        ) {
          this.playback.add(item.id)
          node.entrance = entrance
          if (this.playback.size > 256) {
            const first = this.playback.values().next().value
            if (first) this.playback.delete(first)
          }
        }
        this.nodes.set(item.id, node)
        this.host.append(card)
        void this.media(item.id, node)
      }
      node.card.dataset.style = item.style
      Object.assign(node.card.style, revealStyle(item, item.depth))
      node.image.alt = item.name ?? ''
      node.caption.textContent = [item.name, item.description]
        .filter(Boolean)
        .join(' · ')
      node.caption.hidden = !node.caption.textContent
    }
  }

  private async media(id: string, node: Node) {
    try {
      const bytes = await this.load(id)
      if (this.nodes.get(id) !== node) return
      node.url = URL.createObjectURL(new Blob([bytes]))
      node.image.src = node.url
      await node.image.decode()
      if (this.nodes.get(id) !== node || !node.entrance || this.reduced())
        return
      const animation = node.entrance.animation
      node.entrance = undefined
      if (animation === 'instant') return
      node.anim = node.visual.animate(
        animation === 'fade'
          ? [{ opacity: 0 }, { opacity: 1 }]
          : [
              { transform: 'translateY(-110vh) rotate(-23deg)', opacity: 0.3 },
              {
                transform: 'translateY(4%) rotate(2deg)',
                opacity: 1,
                offset: 0.76,
              },
              { transform: 'none', opacity: 1 },
            ],
        {
          duration: animation === 'fade' ? 350 : 800,
          easing: 'cubic-bezier(.20,.70,.28,1)',
        },
      )
    } catch {
      if (this.nodes.get(id) === node) node.image.removeAttribute('src')
    }
  }
}
