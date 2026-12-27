import { useState } from 'react'
import { type ApiErrorCode, toErrorCode } from '../../services/apiError'
import { deleteFile } from '../../services/filesApi'
import type { SharedFile } from '../../types/generated/SharedFile'

interface Deletion {
  file: SharedFile
  isDeleting: boolean
  errorCode: ApiErrorCode | null
}

/** Two-step deletion. The list is updated by the server event. */
export function useDeleteFile() {
  const [deletion, setDeletion] = useState<Deletion | null>(null)

  function request(file: SharedFile) {
    setDeletion({ file, isDeleting: false, errorCode: null })
  }

  function cancel() {
    setDeletion(null)
  }

  async function confirm() {
    if (!deletion) return
    const { file } = deletion
    setDeletion({ file, isDeleting: true, errorCode: null })
    try {
      await deleteFile(file.id)
      setDeletion(null)
    } catch (error) {
      setDeletion({ file, isDeleting: false, errorCode: toErrorCode(error) })
    }
  }

  return { deletion, request, cancel, confirm }
}
