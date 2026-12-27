import type { InputHTMLAttributes } from 'react'

interface Props extends InputHTMLAttributes<HTMLInputElement> {
  label: string
}

export function TextField({ label, className = '', ...rest }: Props) {
  return (
    <label className="block">
      <span className="mb-1.5 block text-sm font-medium">{label}</span>
      <input
        className={`min-h-12 w-full rounded-lg border border-line bg-canvas px-3.5 text-base ${className}`}
        {...rest}
      />
    </label>
  )
}
