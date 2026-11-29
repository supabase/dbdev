import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { render, screen } from '@testing-library/react'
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
