import { API_ROUTES } from '../config/constants'
import type { LoginRequest } from '../types/generated/LoginRequest'
import type { SessionInfo } from '../types/generated/SessionInfo'
import { requestJson } from './httpClient'

export function getSession(): Promise<SessionInfo> {
  return requestJson(API_ROUTES.session)
}

export function login(request: LoginRequest): Promise<SessionInfo> {
  return requestJson(API_ROUTES.session, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  })
}
