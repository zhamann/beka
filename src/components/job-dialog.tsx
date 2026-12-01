import { IconTrash } from "@tabler/icons-react"
import { actions } from "astro:actions"
import { useId, useState, type ReactElement } from "react"

import { ConfirmDelete } from "@/components/confirm-delete"
import {
  FormDialog,
  resetOnClose,
  type Closable,
} from "@/components/form-dialog"
import { DeductionFields } from "@/components/job-deduction-fields"
import { DepositFields } from "@/components/job-deposit-fields"
import { jobDraft, jobPayload, type JobDraft } from "@/components/job-draft"
import { BonusFields, PayFields } from "@/components/job-pay-fields"
import { LocalTaxFields, W4Fields } from "@/components/job-tax-fields"
import { Button } from "@/components/ui/button"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import type { Account } from "@/server/accounts"
import type { Member } from "@/server/household"
import type { Job } from "@/server/income"

function JobDialogForm({
  job,
  members,
  accounts,
  trigger,
  onClosed,
}: {
  job?: Job
  members: Member[]
  accounts: Account[]
  trigger: ReactElement
} & Closable) {
  const ids = useId()
  const [draft, setDraft] = useState(() => jobDraft(job, members[0]?.id))
  const onChange = (patch: Partial<JobDraft>) =>
    setDraft((current) => ({ ...current, ...patch }))
  const section = { ids, draft, onChange }

  return (
    <FormDialog
      onClosed={onClosed}
      wide
      inlineErrors={false}
      title={job ? `Edit ${job.employer}` : "Add a job"}
      description="Enter it the way your paystub and Form W-4 show it."
      trigger={trigger}
      submitLabel={job ? "Save" : "Add job"}
      onSubmit={() =>
        job
          ? actions.updateJob({ id: job.id, ...jobPayload(draft) })
          : actions.createJob(jobPayload(draft))
      }
      footer={
        job && (
          <ConfirmDelete
            title={`Remove ${job.employer}?`}
            description="Its paychecks disappear from Income and the Dashboard."
            onConfirm={() => actions.deleteJob({ id: job.id })}
            trigger={
              <Button variant="destructive" className="sm:mr-auto">
                <IconTrash />
                Remove
              </Button>
            }
          />
        )
      }
    >
      <div className="grid gap-4 sm:grid-cols-2">
        <Field>
          <FieldLabel htmlFor={`${ids}-member`}>Person</FieldLabel>
          <NativeSelect
            id={`${ids}-member`}
            name="memberId"
            className="w-full"
            value={draft.memberId}
            onChange={(e) => onChange({ memberId: e.target.value })}
          >
            {members.map((member) => (
              <NativeSelectOption key={member.id} value={member.id}>
                {member.name}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Field>
        <Field>
          <FieldLabel htmlFor={`${ids}-employer`}>Employer</FieldLabel>
          <Input
            id={`${ids}-employer`}
            name="employer"
            value={draft.employer}
            onChange={(e) => onChange({ employer: e.target.value })}
          />
        </Field>
      </div>
      <PayFields {...section} />
      <W4Fields {...section} isNew={!job} />
      <LocalTaxFields draft={draft} onChange={onChange} />
      <DeductionFields {...section} />
      <BonusFields {...section} />
      <DepositFields {...section} accounts={accounts} />
    </FormDialog>
  )
}

export const JobDialog = resetOnClose(JobDialogForm)
