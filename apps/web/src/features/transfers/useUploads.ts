import { useState, useSyncExternalStore } from 'react'
import { MAX_CONCURRENT_UPLOADS } from '../../config/constants'
import { uploadFile } from '../../services/filesApi'
import { UploadQueue } from '../../services/uploadQueue'

export function useUploads() {
  const [queue] = useState(() => new UploadQueue(uploadFile, MAX_CONCURRENT_UPLOADS))
  const uploads = useSyncExternalStore(queue.subscribe, queue.getSnapshot)
  return { queue, uploads }
}
