import { type ReactNode, useEffect, useId, useRef } from 'react'
import { Button } from './Button'

interface Props {
  title: string
  confirmLabel: string
  cancelLabel: string
  isBusy: boolean
  onConfirm: () => void
  onCancel: () => void
  children: ReactNode
}

/** Shown while mounted. `<dialog>` provides focus, Escape and an inert background. */
export function ConfirmDialog({ title, confirmLabel, cancelLabel, isBusy, onConfirm, onCancel, children }: Props) {
  const dialogRef = useRef<HTMLDialogElement>(null)
  const titleId = useId()

  useEffect(() => {
    const dialog = dialogRef.current
    dialog?.showModal()
    return () => {
      dialog?.close()
    }
  }, [])

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault()
        onCancel()
      }}
      className="m-auto w-[calc(100%-2rem)] max-w-md rounded-2xl border border-line bg-surface p-6 text-ink backdrop:bg-black/50"
    >
      <h2 id={titleId} className="text-lg font-semibold">
        {title}
      </h2>
      <div className="mt-2 text-muted">{children}</div>
      <div className="mt-6 flex justify-end gap-3">
        <Button variant="secondary" onClick={onCancel} autoFocus>
          {cancelLabel}
        </Button>
        <Button variant="danger" onClick={onConfirm} disabled={isBusy}>
          {confirmLabel}
        </Button>
      </div>
    </dialog>
  )
}
