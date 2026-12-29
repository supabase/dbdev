'use client'

import { CheckIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline'
import { cva, VariantProps } from 'class-variance-authority'
import { HTMLAttributes, useEffect, useRef, useState } from 'react'
import { cn } from '~/lib/utils'
import { Button } from './button'

interface CopyButtonProps extends HTMLAttributes<HTMLButtonElement> {
  getValue: () => string
  variant?: 'light' | 'dark'
}

const CopyButton = ({
  getValue,
  className,
  variant = 'light',
  ...props
}: CopyButtonProps) => {
  const latestCopy = useRef(0)
  const [confirmedCopy, setConfirmedCopy] = useState<number | null>(null)
  const [copyFailed, setCopyFailed] = useState(false)

  useEffect(() => {
    if (confirmedCopy === null) return
    const id = setTimeout(() => setConfirmedCopy(null), 2000)
    return () => clearTimeout(id)
  }, [confirmedCopy])

  return (
    <>
      <Button
        variant="ghost"
        size="icon"
        className={cn(
          'h-8 w-8',
          variant === 'dark' && 'text-muted-foreground hover:text-foreground',
          className
        )}
        onClick={async () => {
          const attempt = ++latestCopy.current
          setCopyFailed(false)
          try {
            await navigator.clipboard.writeText(getValue())
            if (attempt !== latestCopy.current) return
            setConfirmedCopy(attempt)
          } catch {
            if (attempt !== latestCopy.current) return
            setConfirmedCopy(null)
            setCopyFailed(true)
          }
        }}
        {...props}
      >
        <span className="sr-only">Copy</span>
        {confirmedCopy !== null ? (
          <CheckIcon className="h-4 w-4" />
        ) : (
          <ClipboardDocumentIcon className="h-4 w-4" />
        )}
      </Button>
      {copyFailed && <span role="status">Could not copy</span>}
    </>
  )
}

export default CopyButton
