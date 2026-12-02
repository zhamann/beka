use super::{Column, Table};
use crate::command::Kind;
use crate::recurring::link;

const DETAILS: &str = "Free text for agents to read; it replaces what's there.";

pub static MEMBERS: Table = Table {
    name: "members",
    singular: "member",
    label: Some("name"),
    keywords: &[
        "person",
        "people",
        "household",
        "family",
        "spouse",
        "partner",
    ],
    columns: &[
        Column::new(
            "name",
            "name",
            Kind::Text,
            "The person's name, unique in the household.",
        )
        .required(),
        Column::new("details", "details", Kind::Text, DETAILS),
    ],
    order: "name COLLATE NOCASE",
    after_write: None,
};

pub static ACCOUNTS: Table = Table {
    name: "accounts",
    singular: "account",
    label: Some("name"),
    keywords: &[
        "bank", "card", "credit", "loan", "debt", "checking", "savings", "mortgage", "fee",
        "interest",
    ],
    columns: &[
        Column::new(
            "name",
            "name",
            Kind::Text,
            "The account's name, unique in the household.",
        )
        .required(),
        Column::new(
            "kind",
            "kind",
            Kind::Choice(&["checking", "savings", "credit_card", "loan"]),
            "What kind of account it is.",
        )
        .required(),
        Column::new(
            "owner",
            "owner_id",
            Kind::Reference("members"),
            "The member who owns it, by id or name; leave it out for a joint account.",
        ),
        Column::new(
            "interest-rate",
            "interest_rate",
            Kind::Number,
            "Loans only: the yearly interest rate as a percent, like 6.5.",
        ),
        Column::new(
            "minimum-payment",
            "minimum_payment_cents",
            Kind::Money,
            "Loans only: the minimum monthly payment in dollars.",
        ),
        Column::new(
            "annual-fee",
            "annual_fee_cents",
            Kind::Money,
            "Credit cards only: the annual fee in dollars, kept in step as a yearly recurring payment.",
        ),
        Column::new(
            "annual-fee-month",
            "annual_fee_month",
            Kind::Integer,
            "Credit cards only: the month the annual fee posts, 1 to 12.",
        ),
        Column::new(
            "archived",
            "archived",
            Kind::Bool,
            "Whether the account is closed or paid off.",
        ),
        Column::new(
            "details",
            "details",
            Kind::Text,
            "A card's rewards, caps, credits and perks, or a loan's type, due day, escrow and terms. It replaces what's there.",
        ),
    ],
    order: "archived, name COLLATE NOCASE",
    after_write: Some(link::after_account_write),
};

pub static CATEGORIES: Table = Table {
    name: "categories",
    singular: "category",
    label: Some("name"),
    keywords: &["budget", "spending", "income", "excluded", "transfer"],
    columns: &[
        Column::new("name", "name", Kind::Text, "The category's name, unique in the household.")
            .required(),
        Column::new(
            "type",
            "type",
            Kind::Choice(&["spending", "income", "excluded"]),
            "Where its transactions count: as spending, as income, or nowhere (transfers and card payments).",
        )
        .required(),
    ],
    order: "name COLLATE NOCASE",
    after_write: None,
};

pub static JOBS: Table = Table {
    name: "jobs",
    singular: "job",
    label: Some("employer"),
    keywords: &["employer", "work", "career", "benefits", "match", "401k"],
    columns: &[
        Column::new(
            "member",
            "member_id",
            Kind::Reference("members"),
            "The member who works there, by id or name.",
        )
        .required(),
        Column::new("employer", "employer", Kind::Text, "The employer's name.").required(),
        Column::new(
            "deposit-account",
            "deposit_account_id",
            Kind::Reference("accounts"),
            "The account the paycheck lands in, by id or name.",
        ),
        Column::new(
            "details",
            "details",
            Kind::Text,
            "Benefits, employer match and anything else about the job. It replaces what's there.",
        ),
    ],
    order: "employer COLLATE NOCASE",
    after_write: None,
};

pub static PAYSTUBS: Table = Table {
    name: "paystubs",
    singular: "paystub",
    label: None,
    keywords: &[
        "paycheck",
        "pay",
        "salary",
        "wage",
        "gross",
        "net",
        "tax",
        "withholding",
        "deduction",
        "income",
    ],
    columns: &[
        Column::new(
            "job",
            "job_id",
            Kind::Reference("jobs"),
            "The job it's from, by id or employer name.",
        )
        .required(),
        Column::new("date", "date", Kind::Date, "The pay date.").required(),
        Column::new("gross", "gross_cents", Kind::Money, "Gross pay in dollars.").required(),
        Column::new(
            "net",
            "net_cents",
            Kind::Money,
            "Net pay deposited, in dollars.",
        )
        .required(),
        Column::new(
            "lines",
            "lines",
            Kind::Lines,
            "Taxes, deductions and employer contributions as JSON: [{\"name\": \"Federal income tax\", \"amount\": 312.50, \"kind\": \"tax\"}], where kind is tax, pre_tax, post_tax or employer.",
        ),
    ],
    order: "date DESC, id DESC",
    after_write: None,
};

pub static NOTES: Table = Table {
    name: "notes",
    singular: "note",
    label: Some("topic"),
    keywords: &[
        "fact",
        "remember",
        "retirement",
        "insurance",
        "plan",
        "renewal",
        "memo",
        "household",
    ],
    columns: &[
        Column::new(
            "topic",
            "topic",
            Kind::Text,
            "A short topic, like \"Home insurance\".",
        )
        .required(),
        Column::new("text", "text", Kind::Text, "What to remember.").required(),
    ],
    order: "updated DESC, id DESC",
    after_write: None,
};

pub static TRANSACTIONS: Table = Table {
    name: "transactions",
    singular: "transaction",
    label: None,
    keywords: &[
        "charge", "purchase", "payment", "spent", "deposit", "merchant", "expense", "bought",
    ],
    columns: &[
        Column::new("date", "date", Kind::Date, "The date it posted.").required(),
        Column::new(
            "account",
            "account_id",
            Kind::Reference("accounts"),
            "The account it's on, by id or name.",
        )
        .required(),
        Column::new(
            "merchant",
            "merchant",
            Kind::Text,
            "A clean name like \"Walmart\" that groups a merchant's transactions.",
        )
        .required(),
        Column::new(
            "description",
            "description",
            Kind::Text,
            "The original text from the bank.",
        ),
        Column::new(
            "amount",
            "amount_cents",
            Kind::Money,
            "Dollars; negative is money out, positive is money in.",
        )
        .required(),
        Column::new(
            "category",
            "category_id",
            Kind::Reference("categories"),
            "The category, by id or name; Uncategorized when left out.",
        )
        .default("Uncategorized"),
    ],
    order: "date DESC, id DESC",
    after_write: Some(link::after_transaction_write),
};

pub static ALL: [&Table; 7] = [
    &MEMBERS,
    &ACCOUNTS,
    &CATEGORIES,
    &JOBS,
    &PAYSTUBS,
    &NOTES,
    &TRANSACTIONS,
];

pub fn find(name: &str) -> Option<&'static Table> {
    ALL.iter().copied().find(|table| table.name == name)
}

pub fn singular(table: &str) -> String {
    match find(table) {
        Some(table) => table.singular.to_string(),
        None if table == "recurring" => "recurring payment".to_string(),
        None => table.strip_suffix('s').unwrap_or(table).to_string(),
    }
}

pub fn counted(table: &str, count: i64) -> String {
    let noun = match (count, find(table)) {
        (1, _) => singular(table),
        (_, Some(table)) => table.name.to_string(),
        (_, None) if table == "recurring" => "recurring payments".to_string(),
        (_, None) => table.to_string(),
    };
    format!("{count} {noun}")
}
