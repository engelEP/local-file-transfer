import { useCallback, useEffect, useState } from 'react'
import { type ApiErrorCode, toErrorCode } from '../../services/apiError'
import * as sessionApi from '../../services/sessionApi'
import type { LoginRequest } from '../../types/generated/LoginRequest'
import type { SessionInfo } from '../../types/generated/SessionInfo'

export type SessionState =
  | { status: 'loading' }
  | { status: 'anonymous' }
  | { status: 'unreachable'; code: ApiErrorCode }
  | { status: 'authorized'; session: SessionInfo }

async function loadSession(): Promise<SessionState> {
  try {
    return { status: 'authorized', session: await sessionApi.getSession() }
  } catch (error) {
    const code = toErrorCode(error)
    return code === 'unauthorized' ? { status: 'anonymous' } : { status: 'unreachable', code }
  }
}

export function useSession() {
  const [state, setState] = useState<SessionState>({ status: 'loading' })

  const refresh = useCallback(() => {
    void loadSession().then(setState)
  }, [])

  useEffect(refresh, [refresh])

  /** Rejects with `ApiError` so that the form can show the reason. */
  const login = useCallback(async (request: LoginRequest) => {
    setState({ status: 'authorized', session: await sessionApi.login(request) })
  }, [])

  return { state, refresh, login }
}
