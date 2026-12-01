import { IconPencil } from "@tabler/icons-react"

import { AccountActions } from "@/components/account-actions"
import { AccountDialog } from "@/components/account-dialog"
import { CardDialog } from "@/components/card-dialog"
import { LoanDialog } from "@/components/loan-dialog"
import { Button } from "@/components/ui/button"
import type { AccountKind } from "@/lib/accounts"
import type { Account } from "@/server/accounts"
import type { Card, RewardCategory } from "@/server/cards"
import type { Member } from "@/server/household"
import type { Loan } from "@/server/loans"

const NO_REWARD_CATEGORIES: RewardCategory[] = []

export function AccountPageActions({
  account,
  loan,
  card,
  rewardCategories = NO_REWARD_CATEGORIES,
  kinds,
  members,
}: {
  account: Account
  loan?: Loan
  card?: Card
  rewardCategories?: RewardCategory[]
  kinds: AccountKind[]
  members: Member[]
}) {
  const trigger = (
    <Button variant="outline">
      <IconPencil />
      Edit
    </Button>
  )
  return (
    <AccountActions
      account={account}
      backTo={loan ? "/loans" : card ? "/cards" : "/accounts"}
      editDialog={
        card ? (
          <CardDialog
            card={card}
            members={members}
            rewardCategories={rewardCategories}
            trigger={trigger}
          />
        ) : loan ? (
          <LoanDialog loan={loan} members={members} trigger={trigger} />
        ) : (
          <AccountDialog
            account={account}
            kinds={kinds}
            members={members}
            trigger={trigger}
          />
        )
      }
    />
  )
}
