export const API_ROUTES = {
  session: '/api/session',
  events: '/api/events',
  files: '/api/files',
  file: (fileId: string) => `/api/files/${encodeURIComponent(fileId)}`,
  fileContent: (fileId: string) => `/api/files/${encodeURIComponent(fileId)}/content`,
} as const

/** HTTP/1.1 allows 6 connections per origin; the rest are left for SSE and downloads. */
export const MAX_CONCURRENT_UPLOADS = 2

export const PIN_LENGTH = 6
export const MAX_DEVICE_NAME_LENGTH = 40
