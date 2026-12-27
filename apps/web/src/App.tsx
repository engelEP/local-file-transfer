import type { ReactNode } from 'react'
import { Button } from './components/ui/Button'
import { ERROR_MESSAGES, MESSAGES } from './config/messages'
import { LoginForm } from './features/session/LoginForm'
import { useSession } from './features/session/useSession'
import { TransferScreen } from './features/transfers/TransferScreen'

export function App() {
  const { state, refresh, login } = useSession()

  switch (state.status) {
    case 'loading':
      return <Centered>{MESSAGES.session.loading}</Centered>
    case 'anonymous':
      return (
        <Centered>
          <LoginForm onLogin={login} />
        </Centered>
      )
    case 'unreachable':
      return (
        <Centered>
          <div className="max-w-sm text-center">
            <p role="alert" className="mb-5">
              {ERROR_MESSAGES[state.code]}
            </p>
            <Button onClick={refresh}>{MESSAGES.session.retry}</Button>
          </div>
        </Centered>
      )
    case 'authorized':
      return <TransferScreen session={state.session} onConnectionClosed={refresh} />
  }
}

function Centered({ children }: { children: ReactNode }) {
  return <main className="flex min-h-dvh items-center justify-center p-4">{children}</main>
}
