import type { ApiErrorCode } from '../../services/apiError'
import type { LocalUpload } from '../../services/uploadQueue'
import type { Transfer } from '../../types/generated/Transfer'

/** List row: a server transfer, or an upload the server does not know about yet. */
export type TransferRow =
  | { kind: 'server'; id: string; transfer: Transfer; canCancel: boolean }
  | { kind: 'pending'; id: string; fileName: string; sizeBytes: number; isStarting: boolean }
  | { kind: 'rejected'; id: string; fileName: string; code: ApiErrorCode }

/**
 * Combines both sources without duplicates: if the server knows the transfer,
 * its version wins. Ongoing items come first, then the most recent ones.
 */
export function buildTransferRows(
  transfers: readonly Transfer[],
  uploads: readonly LocalUpload[],
): TransferRow[] {
  const knownIds = new Set(transfers.map(({ id }) => id))
  const uploadingIds = new Set(uploads.filter(({ status }) => status.state === 'uploading').map(({ id }) => id))

  const serverRows = transfers.map((transfer): TransferRow => ({
    kind: 'server',
    id: transfer.id,
    transfer,
    canCancel: transfer.status.state === 'active' && uploadingIds.has(transfer.id),
  }))
  const localRows = uploads.filter(({ id }) => !knownIds.has(id)).map(toLocalRow)

  const newestFirst = serverRows.reverse()
  return [
    ...newestFirst.filter(isActive),
    ...localRows,
    ...newestFirst.filter((row) => !isActive(row)),
  ]
}

function toLocalRow({ id, file, status }: LocalUpload): TransferRow {
  return status.state === 'failed'
    ? { kind: 'rejected', id, fileName: file.name, code: status.code }
    : { kind: 'pending', id, fileName: file.name, sizeBytes: file.size, isStarting: status.state === 'uploading' }
}

function isActive(row: TransferRow): boolean {
  return row.kind === 'server' && row.transfer.status.state === 'active'
}
