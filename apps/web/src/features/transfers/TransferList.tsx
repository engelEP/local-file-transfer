import { EmptyMessage, Panel } from '../../components/ui/Panel'
import { MESSAGES } from '../../config/messages'
import { TransferItem } from './TransferItem'
import type { TransferRow } from './transferRows'

interface Props {
  rows: readonly TransferRow[]
  ownDeviceId: string
  onRemove: (id: string) => void
}

export function TransferList({ rows, ownDeviceId, onRemove }: Props) {
  return (
    <Panel title={MESSAGES.transfers.title}>
      {rows.length === 0 ? (
        <EmptyMessage>{MESSAGES.transfers.empty}</EmptyMessage>
      ) : (
        <ul className="divide-y divide-line">
          {rows.map((row) => (
            <TransferItem key={row.id} row={row} ownDeviceId={ownDeviceId} onRemove={onRemove} />
          ))}
        </ul>
      )}
    </Panel>
  )
}
