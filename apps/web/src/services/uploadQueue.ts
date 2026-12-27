import { createUuid } from '../lib/uuid'
import { ApiError, type ApiErrorCode, toErrorCode } from './apiError'

export type UploadStatus = { state: 'queued' } | { state: 'uploading' } | { state: 'failed'; code: ApiErrorCode }

/** An upload started in this browser; `id` is also the id of the server transfer. */
export interface LocalUpload {
  id: string
  file: File
  status: UploadStatus
}

type SendFile = (id: string, file: File, signal: AbortSignal) => Promise<unknown>

/**
 * Upload queue with limited concurrency. It is independent of React and is
 * consumed with `useSyncExternalStore`. Completed uploads leave the queue:
 * from then on only the server describes them.
 */
export class UploadQueue {
  private uploads: readonly LocalUpload[] = []
  private readonly controllers = new Map<string, AbortController>()
  private readonly listeners = new Set<() => void>()

  constructor(
    private readonly sendFile: SendFile,
    private readonly maxConcurrent: number,
  ) {}

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => {
      this.listeners.delete(listener)
    }
  }

  readonly getSnapshot = (): readonly LocalUpload[] => this.uploads

  enqueue(files: readonly File[], maxFileSizeBytes: number): void {
    const added = files.map((file): LocalUpload => ({
      id: createUuid(),
      file,
      // Checked here to avoid sending something that will be rejected.
      status: file.size > maxFileSizeBytes ? { state: 'failed', code: 'fileTooLarge' } : { state: 'queued' },
    }))
    this.update([...this.uploads, ...added])
    this.startPending()
  }

  /** Cancels a pending or active upload, or discards a failed one. */
  remove(id: string): void {
    this.controllers.get(id)?.abort()
    this.update(this.uploads.filter((upload) => upload.id !== id))
  }

  private startPending(): void {
    while (this.controllers.size < this.maxConcurrent) {
      const next = this.uploads.find((upload) => upload.status.state === 'queued')
      if (!next) return
      void this.run(next)
    }
  }

  private async run({ id, file }: LocalUpload): Promise<void> {
    const controller = new AbortController()
    this.controllers.set(id, controller)
    this.setStatus(id, { state: 'uploading' })
    try {
      await this.sendFile(id, file, controller.signal)
      this.update(this.uploads.filter((upload) => upload.id !== id))
    } catch (error) {
      if (!(error instanceof ApiError)) console.error(error)
      this.setStatus(id, { state: 'failed', code: toErrorCode(error) })
    } finally {
      this.controllers.delete(id)
      this.startPending()
    }
  }

  private setStatus(id: string, status: UploadStatus): void {
    this.update(this.uploads.map((upload) => (upload.id === id ? { ...upload, status } : upload)))
  }

  private update(uploads: readonly LocalUpload[]): void {
    this.uploads = uploads
    this.listeners.forEach((listener) => {
      listener()
    })
  }
}
