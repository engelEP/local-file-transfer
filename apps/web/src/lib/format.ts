const BYTES_PER_UNIT = 1024
const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'] as const
const LOCALE = 'en'

export function formatBytes(bytes: number): string {
  let value = bytes
  let unitIndex = 0
  while (value >= BYTES_PER_UNIT && unitIndex < UNITS.length - 1) {
    value /= BYTES_PER_UNIT
    unitIndex += 1
  }
  const number = value.toLocaleString(LOCALE, { maximumFractionDigits: unitIndex === 0 ? 0 : 1 })
  return `${number} ${UNITS[unitIndex] ?? ''}`
}

export function formatSpeed(bytesPerSecond: number): string {
  return `${formatBytes(bytesPerSecond)}/s`
}

/** Rounds down so that 100% is never shown before finishing. */
export function toPercent(transferred: number, total: number): number {
  return total === 0 ? 0 : Math.min(100, Math.floor((transferred / total) * 100))
}
