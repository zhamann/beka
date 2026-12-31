use std::borrow::Cow;

use super::Table;
use crate::command::{Field, Kind, Need};
use crate::recurring::link;

const DETAILS: &str = "Free text for agents to read; it replaces what's there.";

pub static MEMBERS: Table = Table {
    name: "members",
    singular: "member",
    label: Some("name"),
    keywords: "person people household family spouse partner",
    fields: &[
        Field::required(
            "name",
            Kind::Text,
            "The person's name, unique in the household.",
        ),
        Field::optional("details", Kind::Text, DETAILS),
    ],
    order: "name COLLATE NOCASE",
    after_write: None,
};

pub static ACCOUNTS: Table = Table {
    name: "accounts",
    singular: "account",
    label: Some("name"),
    keywords: "bank card credit loan debt checking savings mortgage fee interest",
    fields: &[
        Field::required(
            "name",
            Kind::Text,
            "The account's name, unique in the household.",
        ),
        Field::required(
            "kind",
            Kind::Choice(&["checking", "savings", "credit_card", "loan"]),
            "What kind of account it is.",
        ),
        Field::optional(
            "owner",
            Kind::Reference(&MEMBERS),
            "The member who owns it, by id or name; leave it out for a joint account.",
        ),
        Field::optional(
            "interest-rate",
            Kind::Number,
            "Loans only: the yearly interest rate as a percent, like 6.5.",
        ),
        Field::optional(
            "minimum-payment",
            Kind::Money,
            "Loans only: the minimum monthly payment in dollars.",
        ),
        Field::optional(
            "annual-fee",
            Kind::Money,
            "Credit cards only: the annual fee in dollars, kept in step as a yearly recurring payment.",
        ),
        Field::optional(
            "annual-fee-month",
            Kind::Integer,
            "Credit cards only: the month the annual fee posts, 1 to 12.",
        ),
        Field::optional(
            "archived",
            Kind::Bool,
            "Whether the account is closed or paid off.",
        ),
        Field::optional(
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
    keywords: "budget spending income excluded transfer",
    fields: &[
        Field::required(
            "name",
            Kind::Text,
            "The category's name, unique in the household.",
        ),
        Field::required(
            "type",
            Kind::Choice(&["spending", "income", "excluded"]),
            "Where its transactions count: as spending, as income, or nowhere (transfers and card payments).",
        ),
    ],
    order: "name COLLATE NOCASE",
    after_write: None,
};

pub static JOBS: Table = Table {
    name: "jobs",
    singular: "job",
    label: Some("employer"),
    keywords: "employer work career benefits match 401k",
    fields: &[
        Field::required(
            "member",
            Kind::Reference(&MEMBERS),
            "The member who works there, by id or name.",
        ),
        Field::required("employer", Kind::Text, "The employer's name."),
        Field::optional(
            "deposit-account",
            Kind::Reference(&ACCOUNTS),
            "The account the paycheck lands in, by id or name.",
        ),
        Field::optional(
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
    keywords: "paycheck pay salary wage gross net tax withholding deduction income",
    fields: &[
        Field::required(
            "job",
            Kind::Reference(&JOBS),
            "The job it's from, by id or employer name.",
        ),
        Field::required("date", Kind::Date, "The pay date."),
        Field::required("gross", Kind::Money, "Gross pay in dollars."),
        Field::required("net", Kind::Money, "Net pay deposited, in dollars."),
        Field::optional(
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
    keywords: "fact remember retirement insurance plan renewal memo household",
    fields: &[
        Field::required(
            "topic",
            Kind::Text,
            "A short topic, like \"Home insurance\".",
        ),
        Field::required("text", Kind::Text, "What to remember."),
    ],
    order: "updated DESC, id DESC",
    after_write: None,
};

pub static TRANSACTIONS: Table = Table {
    name: "transactions",
    singular: "transaction",
    label: None,
    keywords: "charge purchase payment spent deposit merchant expense bought",
    fields: &[
        Field::required("date", Kind::Date, "The date it posted."),
        Field::required(
            "account",
            Kind::Reference(&ACCOUNTS),
            "The account it's on, by id or name.",
        ),
        Field::required(
            "merchant",
            Kind::Text,
            "A clean name like \"Walmart\" that groups a merchant's transactions.",
        ),
        Field::optional(
            "description",
            Kind::Text,
            "The original text from the bank.",
        ),
        Field::required(
            "amount",
            Kind::Money,
            "Dollars; negative is money out, positive is money in.",
        ),
        Field::new(
            "category",
            Kind::Reference(&CATEGORIES),
            Need::Default("Uncategorized"),
            Cow::Borrowed("The category, by id or name; Uncategorized when left out."),
        ),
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

pub fn singular(table: &str) -> &str {
    match find(table) {
        Some(table) => table.singular,
        None if table == "recurring" => "recurring payment",
        None => table.strip_suffix('s').unwrap_or(table),
    }
}
