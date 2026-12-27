import { useEffect, useEffectEvent, useState } from 'react'

export interface DroppedFiles {
  files: File[]
  includesFolders: boolean
}

function readDrop(transfer: DataTransfer): DroppedFiles {
  const items = Array.from(transfer.items).filter((item) => item.kind === 'file')
  const isFolder = (item: DataTransferItem) => item.webkitGetAsEntry()?.isDirectory === true
  return {
    files: items
      .filter((item) => !isFolder(item))
      .map((item) => item.getAsFile())
      .filter((file) => file !== null),
    includesFolders: items.some(isFolder),
  }
}

function hasFiles(event: DragEvent): boolean {
  return event.dataTransfer?.types.includes('Files') === true
}

/**
 * Accepts files dropped anywhere in the window. This also prevents the browser
 * from opening the file, replacing the page, when the drop misses the target.
 */
export function useFileDrop(onDrop: (dropped: DroppedFiles) => void): boolean {
  const [isDragging, setIsDragging] = useState(false)
  const handleDropped = useEffectEvent(onDrop)

  useEffect(() => {
    const controller = new AbortController()
    const options = { signal: controller.signal }

    window.addEventListener('dragover', (event) => {
      if (!hasFiles(event)) return
      event.preventDefault()
      setIsDragging(true)
    }, options)
    window.addEventListener('dragleave', (event) => {
      // With no related element, the pointer left the window.
      if (event.relatedTarget === null) setIsDragging(false)
    }, options)
    window.addEventListener('drop', (event) => {
      setIsDragging(false)
      if (!hasFiles(event) || !event.dataTransfer) return
      event.preventDefault()
      handleDropped(readDrop(event.dataTransfer))
    }, options)

    return () => {
      controller.abort()
    }
  }, [])

  return isDragging
}
