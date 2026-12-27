import { describe, expect, it } from 'vitest'
import type { LocalUpload, UploadStatus } from '../../services/uploadQueue'
import type { Transfer } from '../../types/generated/Transfer'
import type { TransferStatus } from '../../types/generated/TransferStatus'
import { applyServerEvent, EMPTY_SHARED_STATE } from './sharedState'
import { buildTransferRows } from './transferRows'

const DEVICE = { id: 'device', name: 'Pixel' }

function createTransfer(id: string, status: TransferStatus, transferredBytes = 0): Transfer {
  return {
    id,
    status,
    transferredBytes,
    direction: 'upload',
    fileName: `${id}.txt`,
    totalBytes: 10,
    bytesPerSecond: 0,
    device: DEVICE,
  }
}

function createUpload(id: string, status: UploadStatus): LocalUpload {
  return { id, status, file: new File(['x'], `${id}.txt`) }
}

describe('applyServerEvent', () => {
  it('updates transfers in place and adds unknown ones', () => {
    const first = applyServerEvent(EMPTY_SHARED_STATE, {
      type: 'transferUpdated',
      transfer: createTransfer('a', { state: 'active' }),
    })
    const updated = createTransfer('a', { state: 'active' }, 5)
    expect(applyServerEvent(first, { type: 'transferUpdated', transfer: updated }).transfers).toEqual([updated])
  })

  it('removes only the deleted file', () => {
    const [kept, removed] = ['kept', 'removed'].map((id) => ({ id, name: id, sizeBytes: 1, sender: DEVICE }))
    if (!kept || !removed) throw new Error('missing fixtures')
    const state = { files: [kept, removed], transfers: [], devices: [] }
    expect(applyServerEvent(state, { type: 'fileRemoved', fileId: 'removed' }).files).toEqual([kept])
  })

  it('replaces the device list and keeps the rest', () => {
    const state = { ...EMPTY_SHARED_STATE, transfers: [createTransfer('a', { state: 'active' })] }
    expect(applyServerEvent(state, { type: 'devicesChanged', devices: [DEVICE] })).toEqual({ ...state, devices: [DEVICE] })
  })

  it('replaces everything with a snapshot', () => {
    const file = { id: 'f', name: 'f.txt', sizeBytes: 1, sender: DEVICE }
    const state = { files: [file], transfers: [createTransfer('a', { state: 'active' })], devices: [DEVICE] }
    expect(applyServerEvent(state, { type: 'snapshot', files: [], transfers: [], devices: [] })).toEqual(EMPTY_SHARED_STATE)
  })
})

describe('buildTransferRows', () => {
  it('prefers the server version and only cancels own active uploads', () => {
    const rows = buildTransferRows(
      [createTransfer('own', { state: 'active' }), createTransfer('other', { state: 'active' })],
      [createUpload('own', { state: 'uploading' })],
    )
    expect(rows.map((row) => [row.id, row.kind === 'server' && row.canCancel])).toEqual([
      ['other', false],
      ['own', true],
    ])
  })

  it('orders active, local and finished rows', () => {
    const rows = buildTransferRows(
      [
        createTransfer('old', { state: 'completed' }),
        createTransfer('active', { state: 'active' }),
        createTransfer('new', { state: 'failed', reason: 'interrupted' }),
      ],
      [createUpload('queued', { state: 'queued' }), createUpload('big', { state: 'failed', code: 'fileTooLarge' })],
    )
    expect(rows.map(({ id, kind }) => `${id}:${kind}`)).toEqual([
      'active:server',
      'queued:pending',
      'big:rejected',
      'new:server',
      'old:server',
    ])
  })
})
