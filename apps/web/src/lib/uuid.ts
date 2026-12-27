const UUID_BYTES = 16

/**
 * UUID v4. `crypto.randomUUID` does not exist when the app is opened at
 * `http://<IP>`, because the browser does not consider it a secure context.
 */
export function createUuid(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(UUID_BYTES))
  const hex = Array.from(bytes, (byte, index) => withVersionBits(byte, index).toString(16).padStart(2, '0')).join('')
  return [hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join('-')
}

/** Version 4 and variant bits from RFC 9562. */
function withVersionBits(byte: number, index: number): number {
  if (index === 6) return (byte & 0x0f) | 0x40
  if (index === 8) return (byte & 0x3f) | 0x80
  return byte
}
