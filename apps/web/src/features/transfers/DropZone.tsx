import { Upload } from 'lucide-react'
import { type ChangeEvent, useRef, useState } from 'react'
import { Button } from '../../components/ui/Button'
import { MESSAGES } from '../../config/messages'
import { formatBytes } from '../../lib/format'
import { useFileDrop } from './useFileDrop'

interface Props {
  maxFileSizeBytes: number
  onFiles: (files: File[]) => void
}

export function DropZone({ maxFileSizeBytes, onFiles }: Props) {
  const inputRef = useRef<HTMLInputElement>(null)
  const [ignoredFolders, setIgnoredFolders] = useState(false)
  const isDragging = useFileDrop(({ files, includesFolders }) => {
    setIgnoredFolders(includesFolders)
    onFiles(files)
  })

  function handleSelection(event: ChangeEvent<HTMLInputElement>) {
    setIgnoredFolders(false)
    onFiles(Array.from(event.target.files ?? []))
    // Allows choosing the same file again.
    event.target.value = ''
  }

  return (
    <section
      className={`rounded-2xl border-2 border-dashed px-5 py-8 text-center transition-colors sm:py-12 ${
        isDragging ? 'border-accent bg-accent-soft' : 'border-line bg-surface'
      }`}
    >
      <h2 className="text-xl font-semibold">{isDragging ? MESSAGES.dropZone.active : MESSAGES.dropZone.title}</h2>
      <p className="mt-1.5 hidden text-muted sm:block">{MESSAGES.dropZone.hint}</p>
      <input ref={inputRef} type="file" multiple hidden onChange={handleSelection} />
      <Button className="mt-5 w-full sm:w-auto" onClick={() => inputRef.current?.click()}>
        <Upload size={18} aria-hidden />
        {MESSAGES.dropZone.select}
      </Button>
      <p className="mt-3 text-sm text-muted">{MESSAGES.dropZone.limit(formatBytes(maxFileSizeBytes))}</p>
      {ignoredFolders && (
        <p role="alert" className="mt-3 text-sm text-danger">
          {MESSAGES.dropZone.foldersIgnored}
        </p>
      )}
    </section>
  )
}
