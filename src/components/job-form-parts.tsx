import { IconChevronDown, IconPlus, IconX } from "@tabler/icons-react"

import type { JobDraft } from "@/components/job-draft"
import { Button } from "@/components/ui/button"
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible"

export interface JobSectionProps {
  ids: string
  draft: JobDraft
  onChange: (patch: Partial<JobDraft>) => void
}

export function RowButton({
  label,
  onClick,
}: {
  label: string
  onClick: () => void
}) {
  return (
    <Button
      type="button"
      variant="ghost"
      className="self-start justify-self-start"
      onClick={onClick}
    >
      <IconPlus />
      {label}
    </Button>
  )
}

export function FoldSection({
  title,
  summary,
  defaultOpen,
  children,
}: {
  title: string
  summary: string
  defaultOpen: boolean
  children: React.ReactNode
}) {
  return (
    <Collapsible defaultOpen={defaultOpen} className="flex flex-col gap-4">
      <CollapsibleTrigger
        render={
          <Button
            type="button"
            variant="ghost"
            className="group/fold h-auto justify-between gap-4 rounded-xl bg-muted/60 px-3 py-2.5 text-left whitespace-normal"
          />
        }
      >
        <span className="flex flex-col">
          <span className="text-base font-medium">{title}</span>
          <span className="text-sm font-normal text-muted-foreground">
            {summary}
          </span>
        </span>
        <IconChevronDown className="shrink-0 transition-transform group-data-[panel-open]/fold:rotate-180" />
      </CollapsibleTrigger>
      <CollapsibleContent
        keepMounted
        className="flex flex-col gap-4 data-[closed]:hidden"
      >
        {children}
      </CollapsibleContent>
    </Collapsible>
  )
}

export function RemoveButton({
  label,
  onClick,
}: {
  label: string
  onClick: () => void
}) {
  return (
    <Button
      type="button"
      variant="ghost"
      size="icon"
      aria-label={label}
      onClick={onClick}
    >
      <IconX />
    </Button>
  )
}
