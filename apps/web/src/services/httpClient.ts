import type { ErrorBody } from '../types/generated/ErrorBody'
import { ApiError } from './apiError'

export async function requestJson<T>(url: string, init?: RequestInit): Promise<T> {
  return (await readJson(await request(url, init))) as T
}

/** The only place in the application that calls `fetch`. Always throws `ApiError`. */
export async function request(url: string, init?: RequestInit): Promise<Response> {
  let response: Response
  try {
    response = await fetch(url, init)
  } catch {
    throw new ApiError('network')
  }
  if (response.ok) {
    return response
  }
  const body = await readJson(response)
  if (isErrorBody(body)) {
    throw new ApiError(body.code, body.message)
  }
  throw new ApiError('network', `Unexpected response: ${response.status}`)
}

async function readJson(response: Response): Promise<unknown> {
  try {
    return await response.json()
  } catch {
    throw new ApiError('network', `Invalid response: ${response.status}`)
  }
}

function isErrorBody(value: unknown): value is ErrorBody {
  return typeof value === 'object' && value !== null && 'code' in value && 'message' in value
}
