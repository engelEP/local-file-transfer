import type { Device } from '../../types/generated/Device'
import type { ServerEvent } from '../../types/generated/ServerEvent'
import type { SharedFile } from '../../types/generated/SharedFile'
import type { Transfer } from '../../types/generated/Transfer'

/** Local copy of the state managed by the server. */
export interface SharedState {
  files: readonly SharedFile[]
  transfers: readonly Transfer[]
  devices: readonly Device[]
}

export const EMPTY_SHARED_STATE: SharedState = { files: [], transfers: [], devices: [] }

export function applyServerEvent(state: SharedState, event: ServerEvent): SharedState {
  switch (event.type) {
    case 'snapshot':
      return { files: event.files, transfers: event.transfers, devices: event.devices }
    case 'devicesChanged':
      return { ...state, devices: event.devices }
    case 'transferUpdated':
      return { ...state, transfers: upsert(state.transfers, event.transfer) }
    case 'fileAdded':
      return { ...state, files: upsert(state.files, event.file) }
    case 'fileRemoved':
      return { ...state, files: state.files.filter(({ id }) => id !== event.fileId) }
  }
}

function upsert<T extends { id: string }>(items: readonly T[], item: T): readonly T[] {
  return items.some(({ id }) => id === item.id)
    ? items.map((existing) => (existing.id === item.id ? item : existing))
    : [...items, item]
}
