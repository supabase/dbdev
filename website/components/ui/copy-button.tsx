'use client'

import { CheckIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline'
import { cva, VariantProps } from 'class-variance-authority'
import { HTMLAttributes, useEffect, useState } from 'react'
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
  const [hasCopied, setHasCopied] = useState(false)
  const [copyFailed, setCopyFailed] = useState(false)

  useEffect(() => {
    let mounted = true

    const id = setTimeout(() => {
      if (mounted) {
        setHasCopied(false)
      }
    }, 2000)

    return () => {
      mounted = false
      clearTimeout(id)
    }
  }, [hasCopied])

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
          setCopyFailed(false)
          try {
            await navigator.clipboard.writeText(getValue())
            setHasCopied(true)
          } catch {
            setHasCopied(false)
            setCopyFailed(true)
          }
        }}
        {...props}
      >
        <span className="sr-only">Copy</span>
        {hasCopied ? (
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
