import type { ApiErrorCode } from '../services/apiError'
import type { FailureReason } from '../types/generated/FailureReason'

/** Every visible text of the interface. */
export const MESSAGES = {
  appName: 'Local File Transfer',
  session: {
    loading: 'Connecting…',
    title: 'Connect this device',
    instructions: 'Enter the PIN shown in the terminal on the computer.',
    pin: 'PIN',
    deviceName: 'Device name',
    submit: 'Connect',
    submitting: 'Connecting…',
    retry: 'Try again',
  },
  connection: {
    connecting: 'Reconnecting…',
    online: 'Connected',
  },
  dropZone: {
    title: 'Send files',
    hint: 'Drag them anywhere on this page or choose them.',
    active: 'Drop to send',
    select: 'Choose files',
    limit: (size: string) => `Up to ${size} per file`,
    foldersIgnored: 'Folders cannot be sent. Compress them into a ZIP file.',
  },
  devices: {
    title: 'Connected devices',
    titleWithCount: (count: number) => `Connected devices (${count})`,
  },
  files: {
    title: 'Available files',
    empty: 'Files sent from any device will appear here.',
    download: 'Download',
    downloadFile: (name: string) => `Download ${name}`,
    deleteFile: (name: string) => `Delete ${name}`,
    retention: (days: number) =>
      `Deleted automatically after ${days} ${days === 1 ? 'day' : 'days'}. Save anything you want to keep.`,
    sentBy: (name: string) => `from ${name}`,
  },
  deleteFile: {
    title: 'Delete this file?',
    warning: 'It will be deleted from the computer and nobody else will be able to download it. This cannot be undone.',
    confirm: 'Delete',
    deleting: 'Deleting…',
    cancel: 'Cancel',
  },
  transfers: {
    title: 'Transfers',
    empty: 'No transfers yet.',
    queued: 'Waiting',
    starting: 'Starting…',
    completed: 'Completed',
    cancel: (name: string) => `Cancel ${name}`,
    dismiss: (name: string) => `Remove ${name} from the list`,
    upload: (device: string) => `Sent by ${device}`,
    download: (device: string) => `Downloaded by ${device}`,
  },
  thisDevice: 'this device',
} as const

export const FAILURE_MESSAGES: Record<FailureReason, string> = {
  interrupted: 'Interrupted: it was cancelled or the connection was lost.',
  storageFull: 'The computer has no space left.',
  internal: 'The computer could not process the file.',
}

export const ERROR_MESSAGES: Record<ApiErrorCode, string> = {
  network: 'Could not reach the computer. Check the Wi-Fi and that the application is still running.',
  unauthorized: 'The session ended. Reload the page and enter the PIN.',
  invalidPin: 'The PIN is incorrect.',
  tooManyAttempts: 'Too many attempts. Wait a minute and try again.',
  forbiddenOrigin: 'The computer rejected the connection. Open the IP address shown in the terminal.',
  invalidRequest: 'The computer did not accept the data that was sent.',
  lengthRequired: 'The browser did not report the file size.',
  fileTooLarge: 'The file exceeds the maximum size.',
  duplicateTransfer: 'This transfer already exists. Choose the file again.',
  notFound: 'The file is no longer available.',
  interrupted: FAILURE_MESSAGES.interrupted,
  storageFull: FAILURE_MESSAGES.storageFull,
  internal: FAILURE_MESSAGES.internal,
}
