import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { act, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, it, vi } from 'vitest'
import PackageVersionSql from '~/components/package-version-sql'
import CopyButton from '~/components/ui/copy-button'
import supabase from '~/lib/supabase'

vi.mock('~/lib/supabase', () => ({ default: { from: vi.fn() } }))

it('loads the expanded version on demand and copies its SQL verbatim', async () => {
  const sql = "-- version two\nselect 'example';\n"
  const eq = vi.fn().mockReturnValue({
    abortSignal: () => ({
      single: async () => ({ data: { sql }, error: null }),
    }),
  })
  vi.mocked(supabase.from).mockReturnValue({ select: () => ({ eq }) } as any)
  const user = userEvent.setup()
  render(
    <QueryClientProvider client={new QueryClient()}>
      <PackageVersionSql id="first" />
      <PackageVersionSql id="second" />
    </QueryClientProvider>
  )
  expect(supabase.from).not.toHaveBeenCalled()
  await user.click(screen.getAllByText('View SQL')[1])
  await user.click(
    await screen.findByRole('button', { name: 'Copy version SQL' })
  )
  expect(supabase.from).toHaveBeenCalledExactlyOnceWith('package_versions')
  expect(eq).toHaveBeenCalledExactlyOnceWith('id', 'second')
  expect(await navigator.clipboard.readText()).toBe(sql)
})

it('reports a denied clipboard write without claiming success', async () => {
  const user = userEvent.setup()
  vi.spyOn(navigator.clipboard, 'writeText').mockRejectedValueOnce(
    new Error('Clipboard denied')
  )
  render(<CopyButton getValue={() => 'select 1;'} />)

  await user.click(screen.getByRole('button', { name: 'Copy' }))
  expect(await screen.findByRole('status')).toHaveTextContent('Could not copy')
})

it('keeps the latest clipboard denial when an older copy finishes late', async () => {
  const user = userEvent.setup()
  let finish!: () => void
  const pending = new Promise<void>((resolve) => {
    finish = resolve
  })
  vi.spyOn(navigator.clipboard, 'writeText')
    .mockReturnValueOnce(pending)
    .mockRejectedValueOnce(new Error('Clipboard denied'))

  render(<CopyButton getValue={() => 'select 1;'} />)
  const button = screen.getByRole('button', { name: 'Copy' })
  const initialIcon = button.querySelector('svg')?.innerHTML
  await user.click(button)
  await user.click(button)
  expect(await screen.findByRole('status')).toHaveTextContent('Could not copy')
  await act(async () => {
    finish()
    await pending
  })
  expect(button.querySelector('svg')?.innerHTML).toEqual(initialIcon)
})

it('ignores an older clipboard denial after a successful retry', async () => {
  const user = userEvent.setup()
  let deny!: () => void
  const pending = new Promise<void>((_, reject) => {
    deny = () => reject(new Error('Clipboard denied'))
  })
  vi.spyOn(navigator.clipboard, 'writeText')
    .mockReturnValueOnce(pending)
    .mockResolvedValueOnce(undefined)

  render(<CopyButton getValue={() => 'select 1;'} />)
  const button = screen.getByRole('button', { name: 'Copy' })
  await user.click(button)
  await user.click(button)
  await act(async () => {
    deny()
    await pending.catch(() => {})
  })
  expect(screen.queryByRole('status')).not.toBeInTheDocument()
})

it('shows confirmation for two seconds after the most recent successful copy', async () => {
  userEvent.setup()
  const write = vi
    .spyOn(navigator.clipboard, 'writeText')
    .mockResolvedValue(undefined)
  render(<CopyButton getValue={() => 'select 1;'} />)
  const button = screen.getByRole('button', { name: 'Copy' })
  const icon = () => button.querySelector('svg')?.innerHTML
  const initial = icon()
  vi.useFakeTimers()
  try {
    await act(async () => button.click())
    const success = icon()
    expect(success).not.toBe(initial)
    act(() => vi.advanceTimersByTime(1800))
    await act(async () => button.click())
    expect(write).toHaveBeenCalledTimes(2)
    act(() => vi.advanceTimersByTime(1999))
    expect(icon()).toBe(success)
    act(() => vi.advanceTimersByTime(1))
    expect(icon()).toBe(initial)
  } finally {
    vi.useRealTimers()
  }
})
