import type { ErrorCode } from '../types/generated/ErrorCode'

/** `network`: there was no response from the server. */
export type ApiErrorCode = ErrorCode | 'network'

export class ApiError extends Error {
  readonly code: ApiErrorCode

  constructor(code: ApiErrorCode, message: string = code) {
    super(message)
    this.name = 'ApiError'
    this.code = code
  }
}

export function toErrorCode(error: unknown): ApiErrorCode {
  return error instanceof ApiError ? error.code : 'network'
}
