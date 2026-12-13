import { ChevronDown, type LucideIcon } from 'lucide-react'
import { useId, useState, type ComponentProps, type ReactNode } from 'react'

type ControlProps = Omit<ComponentProps<'button'>, 'type' | 'className'> & {
  icon?: LucideIcon
  variant?: 'secondary' | 'primary'
}

export function Control({
  icon: Icon,
  variant = 'secondary',
  children,
  ...props
}: ControlProps) {
  return (
    <button type="button" className={`control control--${variant}`} {...props}>
      {Icon && <Icon size={16} aria-hidden="true" />}
      {children}
    </button>
  )
}

export function Disclosure({
  title,
  icon: Icon,
  className,
  children,
}: {
  title: string
  icon: LucideIcon
  className: string
  children: ReactNode
}) {
  const [expanded, setExpanded] = useState(true)
  const id = useId()

  return (
    <section
      className={`disclosure ${className}`}
      aria-labelledby={`${id}-heading`}
      data-expanded={expanded}
    >
      <h2 id={`${id}-heading`}>
        <button
          className="disclosure-toggle"
          type="button"
          aria-expanded={expanded}
          aria-controls={id}
          onClick={() => setExpanded((previous) => !previous)}
        >
          <Icon size={16} aria-hidden="true" />
          <span className="disclosure-title">{title}</span>
          <ChevronDown
            className="disclosure-chevron"
            size={16}
            aria-hidden="true"
          />
        </button>
      </h2>
      <div id={id} className="disclosure-content" hidden={!expanded}>
        {children}
      </div>
    </section>
  )
}
