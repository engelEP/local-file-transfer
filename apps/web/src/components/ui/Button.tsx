import type { ButtonHTMLAttributes } from 'react'

const VARIANT_CLASSES = {
  primary: 'bg-accent text-on-accent px-5 font-medium hover:opacity-90',
  secondary: 'border border-line px-5 font-medium hover:bg-canvas',
  danger: 'bg-danger text-on-danger px-5 font-medium hover:opacity-90',
  icon: 'min-w-11 text-muted hover:bg-canvas hover:text-ink',
} as const

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANT_CLASSES
}

export function Button({ variant = 'primary', className = '', type = 'button', ...rest }: Props) {
  return (
    <button
      type={type}
      className={`inline-flex min-h-11 cursor-pointer items-center justify-center gap-2 rounded-lg transition disabled:cursor-default disabled:opacity-50 ${VARIANT_CLASSES[variant]} ${className}`}
      {...rest}
    />
  )
}
