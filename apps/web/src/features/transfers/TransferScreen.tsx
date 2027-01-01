import { MESSAGES } from '../../config/messages'
import type { SessionInfo } from '../../types/generated/SessionInfo'
import { DeviceList } from '../devices/DeviceList'
import { FileList } from '../files/FileList'
import { DropZone } from './DropZone'
import { TransferList } from './TransferList'
import { buildTransferRows } from './transferRows'
import { useSharedState } from './useSharedState'
import { useUploads } from './useUploads'

interface Props {
  session: SessionInfo
  onConnectionClosed: () => void
}

export function TransferScreen({ session, onConnectionClosed }: Props) {
  const { files, transfers, devices, isOnline } = useSharedState(onConnectionClosed)
  const { queue, uploads } = useUploads()
  const { device, limits } = session

  return (
    <div className="mx-auto max-w-6xl px-4 py-5 sm:px-6 sm:py-8">
      <header className="mb-5 flex flex-wrap items-center justify-between gap-x-4 gap-y-1 sm:mb-8">
        <h1 className="text-lg font-semibold">{MESSAGES.appName}</h1>
        <p className="flex min-w-0 items-center gap-2 text-sm text-muted" role="status">
          <span className={`size-2 shrink-0 rounded-full ${isOnline ? 'bg-accent' : 'bg-danger'}`} aria-hidden />
          <span className="wrap-anywhere">
            {isOnline ? MESSAGES.connection.online : MESSAGES.connection.connecting} · {device.name}
          </span>
        </p>
      </header>
      <main className="grid grid-cols-1 items-start gap-5 lg:grid-cols-2">
        <div className="lg:col-span-2">
          <DropZone
            maxFileSizeBytes={limits.maxFileSizeBytes}
            onFiles={(selected) => {
              queue.enqueue(selected, limits.maxFileSizeBytes)
            }}
          />
        </div>
        <FileList files={files} ownDeviceId={device.id} retentionDays={limits.retentionDays} />
        <TransferList
          rows={buildTransferRows(transfers, uploads)}
          ownDeviceId={device.id}
          onRemove={(id) => {
            queue.remove(id)
          }}
        />
        <div className="lg:col-span-2">
          <DeviceList devices={devices} ownDeviceId={device.id} isOnline={isOnline} />
        </div>
      </main>
    </div>
  )
}
