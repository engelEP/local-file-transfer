import { ConfirmDialog } from '../../components/ui/ConfirmDialog'
import { ERROR_MESSAGES, MESSAGES } from '../../config/messages'
import type { ApiErrorCode } from '../../services/apiError'

interface Props {
  fileName: string
  isDeleting: boolean
  errorCode: ApiErrorCode | null
  onConfirm: () => void
  onCancel: () => void
}

export function DeleteFileDialog({ fileName, isDeleting, errorCode, onConfirm, onCancel }: Props) {
  return (
    <ConfirmDialog
      title={MESSAGES.deleteFile.title}
      confirmLabel={isDeleting ? MESSAGES.deleteFile.deleting : MESSAGES.deleteFile.confirm}
      cancelLabel={MESSAGES.deleteFile.cancel}
      isBusy={isDeleting}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p className="font-medium wrap-anywhere text-ink">{fileName}</p>
      <p className="mt-2">{MESSAGES.deleteFile.warning}</p>
      {errorCode && (
        <p role="alert" className="mt-3 text-sm text-danger">
          {ERROR_MESSAGES[errorCode]}
        </p>
      )}
    </ConfirmDialog>
  )
}
