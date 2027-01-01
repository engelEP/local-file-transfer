import { X } from 'lucide-react'
import type { ReactNode } from 'react'
import { Button } from '../../components/ui/Button'
import { ProgressBar } from '../../components/ui/ProgressBar'
import { ERROR_MESSAGES, FAILURE_MESSAGES, MESSAGES } from '../../config/messages'
import { formatBytes, formatSpeed, toPercent } from '../../lib/format'
import type { Transfer } from '../../types/generated/Transfer'
import type { TransferRow } from './transferRows'

interface Props {
  row: TransferRow
  ownDeviceId: string
  onRemove: (id: string) => void
}

export function TransferItem({ row, ownDeviceId, onRemove }: Props) {
  switch (row.kind) {
    case 'server': {
      const { fileName } = row.transfer
      return (
        <ItemLayout
          fileName={fileName}
          action={
            row.canCancel && <RemoveButton label={MESSAGES.transfers.cancel(fileName)} onClick={() => { onRemove(row.id) }} />
          }
        >
          <p className="wrap-anywhere text-sm text-muted">{describeOrigin(row.transfer, ownDeviceId)}</p>
          <TransferProgress transfer={row.transfer} />
        </ItemLayout>
      )
    }
    case 'pending':
      return (
        <ItemLayout
          fileName={row.fileName}
          action={<RemoveButton label={MESSAGES.transfers.cancel(row.fileName)} onClick={() => { onRemove(row.id) }} />}
        >
          <p className="text-sm text-muted">
            {row.isStarting ? MESSAGES.transfers.starting : MESSAGES.transfers.queued} · {formatBytes(row.sizeBytes)}
          </p>
        </ItemLayout>
      )
    case 'rejected':
      return (
        <ItemLayout
          fileName={row.fileName}
          action={<RemoveButton label={MESSAGES.transfers.dismiss(row.fileName)} onClick={() => { onRemove(row.id) }} />}
        >
          <p role="alert" className="text-sm text-danger">
            {ERROR_MESSAGES[row.code]}
          </p>
        </ItemLayout>
      )
  }
}

function describeOrigin({ direction, device }: Transfer, ownDeviceId: string): string {
  return MESSAGES.transfers[direction](device.id === ownDeviceId ? MESSAGES.thisDevice : device.name)
}

function TransferProgress({ transfer }: { transfer: Transfer }) {
  const { status, fileName, transferredBytes, totalBytes, bytesPerSecond } = transfer
  switch (status.state) {
    case 'completed':
      return (
        <p className="text-sm tabular-nums text-muted">
          {MESSAGES.transfers.completed} · {formatBytes(totalBytes)} · {formatSpeed(bytesPerSecond)}
        </p>
      )
    case 'failed':
      return <p className="text-sm text-danger">{FAILURE_MESSAGES[status.reason]}</p>
    case 'active': {
      const percent = toPercent(transferredBytes, totalBytes)
      return (
        <div className="mt-2 space-y-1.5">
          <ProgressBar percent={percent} label={fileName} />
          <p className="flex justify-between gap-3 text-sm tabular-nums text-muted">
            <span>
              {percent}% · {formatBytes(transferredBytes)} / {formatBytes(totalBytes)}
            </span>
            <span>{formatSpeed(bytesPerSecond)}</span>
          </p>
        </div>
      )
    }
  }
}

interface ItemLayoutProps {
  fileName: string
  action: ReactNode
  children: ReactNode
}

function ItemLayout({ fileName, action, children }: ItemLayoutProps) {
  return (
    <li className="flex items-center gap-2 py-3 pr-3 pl-5">
      <div className="min-w-0 flex-1">
        <p className="wrap-anywhere font-medium" title={fileName}>
          {fileName}
        </p>
        {children}
      </div>
      {action}
    </li>
  )
}

function RemoveButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button variant="icon" aria-label={label} title={label} onClick={onClick}>
      <X size={18} aria-hidden />
    </Button>
  )
}
