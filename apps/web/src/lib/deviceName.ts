const KNOWN_DEVICES: readonly (readonly [RegExp, string])[] = [
  [/Android/, 'Android'],
  [/iPhone/, 'iPhone'],
  [/iPad/, 'iPad'],
  [/Windows/, 'Windows PC'],
  [/Macintosh/, 'Mac'],
  [/Linux/, 'Linux PC'],
]
const UNKNOWN_DEVICE = 'My device'

/** Initial name, which the user can change. */
export function suggestDeviceName(userAgent: string): string {
  return KNOWN_DEVICES.find(([pattern]) => pattern.test(userAgent))?.[1] ?? UNKNOWN_DEVICE
}
