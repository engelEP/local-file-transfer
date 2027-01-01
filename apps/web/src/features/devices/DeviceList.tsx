import { EmptyMessage, Panel } from '../../components/ui/Panel'
import { MESSAGES } from '../../config/messages'
import type { Device } from '../../types/generated/Device'

interface Props {
  devices: readonly Device[]
  ownDeviceId: string
  /** While offline the last known list may be wrong, so it is not shown. */
  isOnline: boolean
}

export function DeviceList({ devices, ownDeviceId, isOnline }: Props) {
  if (!isOnline) {
    return (
      <Panel title={MESSAGES.devices.title}>
        <EmptyMessage>{MESSAGES.connection.connecting}</EmptyMessage>
      </Panel>
    )
  }
  return (
    <Panel title={MESSAGES.devices.titleWithCount(devices.length)}>
      <ul className="divide-y divide-line">
        {devices.map((device) => (
          <li key={device.id} className="flex items-center gap-3 px-5 py-3">
            <span className="size-2 shrink-0 rounded-full bg-accent" aria-hidden />
            <span className="wrap-anywhere font-medium" title={device.name}>
              {device.name}
            </span>
            {device.id === ownDeviceId && <span className="shrink-0 text-sm text-muted">{MESSAGES.thisDevice}</span>}
          </li>
        ))}
      </ul>
    </Panel>
  )
}
