import { Download, Trash2 } from 'lucide-react'
import { Button } from '../../components/ui/Button'
import { EmptyMessage, Panel } from '../../components/ui/Panel'
import { API_ROUTES } from '../../config/constants'
import { MESSAGES } from '../../config/messages'
import { formatBytes } from '../../lib/format'
import type { SharedFile } from '../../types/generated/SharedFile'
import { DeleteFileDialog } from './DeleteFileDialog'
import { useDeleteFile } from './useDeleteFile'

interface Props {
  files: readonly SharedFile[]
  ownDeviceId: string
  /** `null`: files do not expire. */
  retentionDays: number | null
}

export function FileList({ files, ownDeviceId, retentionDays }: Props) {
  const { deletion, request, cancel, confirm } = useDeleteFile()

  return (
    <Panel title={MESSAGES.files.title}>
      {files.length === 0 ? (
        <EmptyMessage>{MESSAGES.files.empty}</EmptyMessage>
      ) : (
        <ul className="divide-y divide-line">
          {files.toReversed().map((file) => (
            <FileItem key={file.id} file={file} isOwn={file.sender.id === ownDeviceId} onDelete={request} />
          ))}
        </ul>
      )}
      {retentionDays !== null && (
        <p className="border-t border-line px-5 py-3 text-sm text-muted">{MESSAGES.files.retention(retentionDays)}</p>
      )}
      {deletion && (
        <DeleteFileDialog
          fileName={deletion.file.name}
          isDeleting={deletion.isDeleting}
          errorCode={deletion.errorCode}
          onConfirm={() => void confirm()}
          onCancel={cancel}
        />
      )}
    </Panel>
  )
}

interface FileItemProps {
  file: SharedFile
  isOwn: boolean
  onDelete: (file: SharedFile) => void
}

function FileItem({ file, isOwn, onDelete }: FileItemProps) {
  return (
    <li className="flex items-center gap-1 py-3 pr-3 pl-5">
      <div className="min-w-0 flex-1">
        <p className="wrap-anywhere font-medium" title={file.name}>
          {file.name}
        </p>
        <p className="wrap-anywhere text-sm text-muted">
          {formatBytes(file.sizeBytes)} · {MESSAGES.files.sentBy(isOwn ? MESSAGES.thisDevice : file.sender.name)}
        </p>
      </div>
      <a
        href={API_ROUTES.fileContent(file.id)}
        download={file.name}
        aria-label={MESSAGES.files.downloadFile(file.name)}
        className="inline-flex min-h-11 items-center gap-2 rounded-lg px-3 font-medium text-accent hover:bg-accent-soft"
      >
        <Download size={18} aria-hidden />
        <span className="hidden sm:inline">{MESSAGES.files.download}</span>
      </a>
      <Button
        variant="icon"
        aria-label={MESSAGES.files.deleteFile(file.name)}
        title={MESSAGES.files.deleteFile(file.name)}
        onClick={() => {
          onDelete(file)
        }}
      >
        <Trash2 size={18} aria-hidden />
      </Button>
    </li>
  )
}
