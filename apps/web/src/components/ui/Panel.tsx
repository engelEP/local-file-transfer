import type { ReactNode } from 'react'

interface Props {
  title: string
  children: ReactNode
}

export function Panel({ title, children }: Props) {
  return (
    <section className="rounded-2xl border border-line bg-surface">
      <h2 className="border-b border-line px-5 py-3.5 font-semibold">{title}</h2>
      {children}
    </section>
  )
}

export function EmptyMessage({ children }: { children: ReactNode }) {
  return <p className="px-5 py-8 text-center text-muted">{children}</p>
}
