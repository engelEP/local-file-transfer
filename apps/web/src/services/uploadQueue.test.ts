import { describe, expect, it, vi } from 'vitest'
import { ApiError } from './apiError'
import { UploadQueue } from './uploadQueue'

const MAX_SIZE = 100

function createFile(name: string, size = 1): File {
  return new File(['x'.repeat(size)], name)
}

/** Transport whose uploads finish when the test decides. */
function createTransport() {
  const pending = new Map<string, PromiseWithResolvers<undefined>>()
  const signals = new Map<string, AbortSignal>()
  const send = vi.fn((_id: string, file: File, signal: AbortSignal) => {
    const deferred = Promise.withResolvers<undefined>()
    pending.set(file.name, deferred)
    signals.set(file.name, signal)
    signal.addEventListener('abort', () => {
      deferred.reject(new ApiError('network'))
    })
    return deferred.promise
  })
  return { send, pending, signals }
}

function summarize(queue: UploadQueue): string[] {
  return queue.getSnapshot().map(({ file, status }) => `${file.name}:${status.state}`)
}

describe('UploadQueue', () => {
  it('limits concurrency and continues when an upload finishes', async () => {
    const { send, pending } = createTransport()
    const queue = new UploadQueue(send, 2)
    queue.enqueue(['a', 'b', 'c'].map((name) => createFile(name)), MAX_SIZE)
    expect(summarize(queue)).toEqual(['a:uploading', 'b:uploading', 'c:queued'])

    pending.get('a')?.resolve(undefined)
    await vi.waitFor(() => {
      expect(summarize(queue)).toEqual(['b:uploading', 'c:uploading'])
    })
  })

  it('keeps failures visible with their cause and moves on', async () => {
    const { send, pending } = createTransport()
    const queue = new UploadQueue(send, 1)
    queue.enqueue([createFile('a'), createFile('b')], MAX_SIZE)
    pending.get('a')?.reject(new ApiError('storageFull'))
    await vi.waitFor(() => {
      expect(summarize(queue)).toEqual(['a:failed', 'b:uploading'])
    })
    expect(queue.getSnapshot()[0]?.status).toEqual({ state: 'failed', code: 'storageFull' })
  })

  it('rejects oversized files without sending them', () => {
    const { send } = createTransport()
    const queue = new UploadQueue(send, 1)
    queue.enqueue([createFile('big', MAX_SIZE + 1)], MAX_SIZE)
    expect(queue.getSnapshot()[0]?.status).toEqual({ state: 'failed', code: 'fileTooLarge' })
    expect(send).not.toHaveBeenCalled()
  })

  it('aborts a cancelled upload and frees its slot', async () => {
    const { send, signals } = createTransport()
    const queue = new UploadQueue(send, 1)
    queue.enqueue([createFile('a'), createFile('b')], MAX_SIZE)
    queue.remove(queue.getSnapshot()[0]?.id ?? '')
    expect(signals.get('a')?.aborted).toBe(true)
    await vi.waitFor(() => {
      expect(summarize(queue)).toEqual(['b:uploading'])
    })
  })
})
