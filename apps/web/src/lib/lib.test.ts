import { describe, expect, it } from 'vitest'
import { formatBytes, toPercent } from './format'
import { createUuid } from './uuid'

describe('format', () => {
  it('chooses a readable unit', () => {
    expect(formatBytes(0)).toBe('0 B')
    expect(formatBytes(1536)).toBe('1.5 KB')
    expect(formatBytes(10 * 1024 ** 3)).toBe('10 GB')
  })

  it('never reports 100% early nor divides by zero', () => {
    expect(toPercent(999, 1000)).toBe(99)
    expect(toPercent(1000, 1000)).toBe(100)
    expect(toPercent(0, 0)).toBe(0)
  })
})

describe('createUuid', () => {
  it('creates distinct version 4 identifiers', () => {
    const ids = Array.from({ length: 100 }, createUuid)
    expect(new Set(ids).size).toBe(ids.length)
    for (const id of ids) {
      expect(id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/)
    }
  })
})
