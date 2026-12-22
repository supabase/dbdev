import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const { mockSignUp, mockPush, mockReplace, mockToastSuccess } = vi.hoisted(
  () => ({
    mockSignUp: vi.fn(),
    mockPush: vi.fn(),
    mockReplace: vi.fn(),
    mockToastSuccess: vi.fn(),
  })
)

vi.mock('~/lib/supabase', () => ({
  default: { auth: { signUp: mockSignUp } },
}))

vi.mock('next/router', () => ({
  useRouter: () => ({ push: mockPush, replace: mockReplace }),
}))

vi.mock('~/hooks/use-toast', () => ({
  toast: { success: mockToastSuccess },
}))

vi.mock('~/components/layouts/Layout', () => ({
  default: ({ children }: { children: React.ReactNode }) => children,
}))

import SignUpPage from '~/pages/sign-up'

function submitSignUpForm() {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <SignUpPage />
    </QueryClientProvider>
  )

  const fill = (label: string, value: string) =>
    fireEvent.change(screen.getByLabelText(label), { target: { value } })

  fill('Display Name', 'Test User')
  fill('Handle', 'testuser')
  fill('Email address', 'test@example.com')
  fill('Password', 'Passw0rd!123')
  fireEvent.click(screen.getByRole('button', { name: 'Sign Up' }))
}

describe('Sign Up Integration', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('goes to the home page when sign up returns a session', async () => {
    mockSignUp.mockResolvedValue({
      data: { session: { access_token: 'token-123' } },
      error: null,
    })

    submitSignUpForm()

    await waitFor(() => expect(mockReplace).toHaveBeenCalledWith('/'))
    expect(mockPush).not.toHaveBeenCalled()
    expect(mockToastSuccess).toHaveBeenCalledWith(
      'You have signed up successfully!'
    )
  })

  it('goes to the sign-in page when the email must be confirmed first', async () => {
    mockSignUp.mockResolvedValue({ data: { session: null }, error: null })

    submitSignUpForm()

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith('/sign-in'))
    expect(mockReplace).not.toHaveBeenCalled()
    expect(mockToastSuccess).toHaveBeenCalledWith(
      'You have signed up successfully! Please check your email to confirm your account.'
    )
  })
})
