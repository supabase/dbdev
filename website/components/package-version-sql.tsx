import { useQuery } from '@tanstack/react-query'
import { useState } from 'react'
import CopyButton from '~/components/ui/copy-button'
import supabase from '~/lib/supabase'

export default function PackageVersionSql({ id }: { id: string }) {
  const [open, setOpen] = useState(false)
  const query = useQuery({
    queryKey: ['package-version-sql', id],
    enabled: open,
    queryFn: async ({ signal }) => {
      const { data, error } = await supabase
        .from('package_versions')
        .select('sql')
        .eq('id', id)
        .abortSignal(signal)
        .single()
      if (error) throw error
      return data.sql
    },
  })

  const sql = query.data

  return (
    <details onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary className="cursor-pointer">View SQL</summary>
      {open &&
        (query.isError ? (
          <button type="button" onClick={() => query.refetch()}>
            Could not load SQL. Retry
          </button>
        ) : query.isPending ? (
          <p>Loading SQL…</p>
        ) : sql == null ? (
          <p>No SQL available for this version.</p>
        ) : (
          <>
            <CopyButton
              aria-label="Copy version SQL"
              getValue={() => sql}
            />
            <pre className="overflow-x-auto">
              <code>{sql}</code>
            </pre>
          </>
        ))}
    </details>
  )
}
