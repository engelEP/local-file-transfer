import { type SubmitEvent, useState } from 'react'
import { Button } from '../../components/ui/Button'
import { TextField } from '../../components/ui/TextField'
import { MAX_DEVICE_NAME_LENGTH, PIN_LENGTH } from '../../config/constants'
import { ERROR_MESSAGES, MESSAGES } from '../../config/messages'
import { suggestDeviceName } from '../../lib/deviceName'
import { type ApiErrorCode, toErrorCode } from '../../services/apiError'
import type { LoginRequest } from '../../types/generated/LoginRequest'

interface Props {
  onLogin: (request: LoginRequest) => Promise<void>
}

export function LoginForm({ onLogin }: Props) {
  const [pin, setPin] = useState('')
  const [deviceName, setDeviceName] = useState(() => suggestDeviceName(navigator.userAgent))
  const [errorCode, setErrorCode] = useState<ApiErrorCode | null>(null)
  const [isSubmitting, setIsSubmitting] = useState(false)

  async function submit() {
    setIsSubmitting(true)
    setErrorCode(null)
    try {
      await onLogin({ pin, deviceName })
    } catch (error) {
      setErrorCode(toErrorCode(error))
      setPin('')
      setIsSubmitting(false)
    }
  }

  function handleSubmit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()
    void submit()
  }

  return (
    <form onSubmit={handleSubmit} className="w-full max-w-sm space-y-5 rounded-2xl border border-line bg-surface p-6">
      <div>
        <h1 className="text-xl font-semibold">{MESSAGES.session.title}</h1>
        <p className="mt-1.5 text-muted">{MESSAGES.session.instructions}</p>
      </div>
      <TextField
        label={MESSAGES.session.pin}
        value={pin}
        onChange={(event) => {
          setPin(event.target.value.replace(/\D/g, ''))
        }}
        inputMode="numeric"
        autoComplete="one-time-code"
        maxLength={PIN_LENGTH}
        required
        autoFocus
        className="text-center font-mono text-2xl tracking-[0.4em]"
      />
      <TextField
        label={MESSAGES.session.deviceName}
        value={deviceName}
        onChange={(event) => {
          setDeviceName(event.target.value)
        }}
        maxLength={MAX_DEVICE_NAME_LENGTH}
        required
      />
      {errorCode && (
        <p role="alert" className="text-sm text-danger">
          {ERROR_MESSAGES[errorCode]}
        </p>
      )}
      <Button type="submit" className="w-full" disabled={isSubmitting || pin.length !== PIN_LENGTH}>
        {isSubmitting ? MESSAGES.session.submitting : MESSAGES.session.submit}
      </Button>
    </form>
  )
}
