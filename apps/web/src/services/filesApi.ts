import { API_ROUTES } from '../config/constants'
import type { SharedFile } from '../types/generated/SharedFile'
import { request, requestJson } from './httpClient'

/** The browser reads the `File` from disk as it sends it. */
export function uploadFile(transferId: string, file: File, signal: AbortSignal): Promise<SharedFile> {
  const params = new URLSearchParams({ transferId, name: file.name })
  return requestJson(`${API_ROUTES.files}?${params.toString()}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/octet-stream' },
    body: file,
    signal,
  })
}

export async function deleteFile(fileId: string): Promise<void> {
  await request(API_ROUTES.file(fileId), { method: 'DELETE' })
}
