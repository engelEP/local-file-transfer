import { API_ROUTES } from '../config/constants'
import type { ServerEvent } from '../types/generated/ServerEvent'

export interface EventStreamHandlers {
  onOpen: () => void
  onEvent: (event: ServerEvent) => void
  /** Temporary interruption: the browser is already retrying. */
  onInterrupted: () => void
  /** The server rejected the connection and the browser will not retry. */
  onClosed: () => void
}

/** Opens the real-time channel and returns the function that closes it. */
export function openEventStream(handlers: EventStreamHandlers): () => void {
  const source = new EventSource(API_ROUTES.events)
  source.onopen = handlers.onOpen
  source.onmessage = (message: MessageEvent<string>) => {
    handlers.onEvent(JSON.parse(message.data) as ServerEvent)
  }
  source.onerror = () => {
    if (source.readyState === EventSource.CLOSED) {
      handlers.onClosed()
    } else {
      handlers.onInterrupted()
    }
  }
  return () => {
    source.close()
  }
}
