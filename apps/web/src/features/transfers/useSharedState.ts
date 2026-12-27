import { useEffect, useReducer, useState } from 'react'
import { openEventStream } from '../../services/eventStream'
import { applyServerEvent, EMPTY_SHARED_STATE } from './sharedState'

/** `onClosed` must be stable: changing it restarts the connection. */
export function useSharedState(onClosed: () => void) {
  const [state, dispatch] = useReducer(applyServerEvent, EMPTY_SHARED_STATE)
  const [isOnline, setIsOnline] = useState(false)

  useEffect(
    () =>
      openEventStream({
        onOpen: () => {
          setIsOnline(true)
        },
        onEvent: dispatch,
        onInterrupted: () => {
          setIsOnline(false)
        },
        onClosed,
      }),
    [onClosed],
  )

  return { ...state, isOnline }
}
