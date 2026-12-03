pub mod income;
pub mod overview;
pub mod spending;
mod status;

use rusqlite::Connection;
use serde_json::Value;

use crate::command::{Command, Field, Handler, Input, Kind};
use crate::error::Result;
use crate::{notes, on};

type View = fn(&Connection, &Input) -> Result<Value>;

fn with_notes(view: View) -> Handler {
    Handler::Read(Box::new(move |conn, input| {
        let mut shown = view(conn, input)?;
        shown["notes"] = notes::all(conn)?;
        Ok(shown)
    }))
}

pub fn monthly(command: Command) -> Command {
    let [from, to] = on::month_fields();
    command.field(from).field(to).field(on::field())
}

pub fn commands() -> Vec<Command> {
    vec![
        monthly(
            Command::new(
                "overview",
                "Each month's income (transactions in an income category, so paycheck deposits count and paystubs don't), recurring payments, other spending and what was left over, with the average over complete months. Every note comes along, since notes hold what the records don't show yet. To show it to a person, draw it with `beka render overview`.",
                with_notes(overview::overview),
            )
            .keywords(&[
                "summary", "cash", "flow", "left", "over", "saved", "save", "month", "budget",
                "net", "dashboard",
            ]),
        ),
        monthly(
            Command::new(
                "spending",
                "Spending by month and category, each with the part that went to recurring payments, and each category's average over complete months, with every note. To show it to a person, draw it with `beka render spending`.",
                with_notes(spending::spending),
            )
            .keywords(&[
                "spend", "spent", "category", "categories", "groceries", "dining", "month",
                "expenses", "cost", "much", "budget", "show", "breakdown", "break",
            ])
            .field(Field::flag(
                "category",
                Kind::Reference("categories"),
                "Show only this category, by id or name.",
            )),
        ),
        monthly(
            Command::new(
                "income",
                "Income by month: the total and each merchant's income transactions, with that month's paystubs by job alongside (gross, lines totaled by name, net) to explain the paychecks. Paystubs never add to the total. Every note comes along too. To show it to a person, draw it with `beka render income`.",
                with_notes(income::income),
            )
            .keywords(&[
                "paycheck", "paystub", "salary", "earned", "wages", "deposits", "pay", "taxes",
                "withholding",
            ]),
        ),
        Command::new(
            "status",
            "What needs attention: transactions not imported lately, uncategorized transactions and recurring payments that are overdue, and every note.",
            with_notes(status::status),
        )
        .keywords(&[
            "reminders", "stale", "attention", "todo", "overdue", "missing", "fresh", "check",
            "late",
        ])
        .field(on::field()),
    ]
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::household::Household;

    const ON: &str = "2026-05-10";

    fn household() -> Household {
        let household = Household::with_checking();
        household.run(&["categories", "add", "--name", "Salary", "--type", "income"]);
        household.run(&[
            "categories",
            "add",
            "--name",
            "Transfers",
            "--type",
            "excluded",
        ]);
        household.run(&["members", "add", "--name", "Sam"]);
        household.run(&["jobs", "add", "--member", "Sam", "--employer", "Acme"]);
        household.import(
            &[
                "2026-03-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-04-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-04-12,Market,MARKET,-80.00,Uncategorized,Checking",
                "2026-04-15,Side Gig,PAYMENT,250.00,Salary,Checking",
                "2026-04-30,Acme,PAYROLL,2200.00,Salary,Checking",
                "2026-04-20,Savings,TRANSFER,-500.00,Transfers,Checking",
            ],
            ON,
        );
        household.run(&[
            "recurring",
            "add",
            "--merchant",
            "Netflix",
            "--frequency",
            "monthly",
        ]);
        household.run(&[
            "paystubs",
            "add",
            "--job",
            "Acme",
            "--date",
            "2026-04-30",
            "--gross",
            "3000",
            "--net",
            "2200",
            "--lines",
            r#"[{"name": "Federal income tax", "amount": 500, "kind": "tax"}, {"name": "Federal income tax", "amount": 100, "kind": "tax"}, {"name": "401(k)", "amount": 200, "kind": "pre_tax"}]"#,
        ]);
        household
    }

    fn parsed(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    fn month<'a>(shown: &'a Value, month: &str) -> &'a Value {
        shown["months"]
            .as_array()
            .unwrap()
            .iter()
            .find(|shown| shown["month"] == month)
            .unwrap()
    }

    #[test]
    fn views_carry_every_note() {
        let household = household();
        for view in ["overview", "spending", "income", "status"] {
            assert_eq!(
                household.run(&[view, "--on", ON])["notes"],
                json!([]),
                "{view}"
            );
        }
        household.run(&[
            "notes",
            "add",
            "--topic",
            "Partner's pay",
            "--text",
            "Deposits go to an account not imported yet.",
        ]);
        for view in ["overview", "spending", "income", "status"] {
            let notes = &household.run(&[view, "--on", ON])["notes"];
            assert_eq!(notes[0]["topic"], "Partner's pay", "{view}");
            assert_eq!(notes.as_array().unwrap().len(), 1, "{view}");
        }
    }

    #[test]
    fn overview_splits_each_month_into_income_recurring_and_spending() {
        let shown = household().run(&["overview", "--from", "2026-03", "--on", ON]);
        assert_eq!(
            *month(&shown, "2026-04"),
            parsed(
                r#"{"month": "2026-04", "complete": true,
                    "income": 2450.00,
                    "recurring": 15.49, "spending": 80.00, "left_over": 2354.51}"#
            )
        );
        assert_eq!(month(&shown, "2026-05")["complete"], false);
        assert_eq!(shown["average"]["months"], 2);
        assert_eq!(shown["average"]["spending"], parsed("40.00"));
    }

    #[test]
    fn overview_never_adds_paystubs_to_income() {
        let household = household();
        household.run(&[
            "paystubs",
            "add",
            "--job",
            "Acme",
            "--date",
            "2026-04-15",
            "--gross",
            "1000",
            "--net",
            "800",
            "--lines",
            "[]",
        ]);
        let shown = household.run(&[
            "overview", "--from", "2026-04", "--to", "2026-04", "--on", ON,
        ]);
        assert_eq!(month(&shown, "2026-04")["income"], parsed("2450.00"));
    }

    #[test]
    fn income_totals_paystub_lines_by_name() {
        let shown =
            household().run(&["income", "--from", "2026-04", "--to", "2026-04", "--on", ON]);
        let april = month(&shown, "2026-04");
        assert_eq!(april["total"], parsed("2450.00"));
        let job = &april["paystubs"][0];
        assert_eq!(
            (job["job"].clone(), job["net"].clone()),
            (json!("Acme"), parsed("2200.00"))
        );
        assert_eq!(
            job["lines"],
            parsed(
                r#"[{"name": "Federal income tax", "kind": "tax", "amount": 600.00},
                    {"name": "401(k)", "kind": "pre_tax", "amount": 200.00}]"#
            )
        );
        assert_eq!(
            april["sources"],
            parsed(
                r#"[{"merchant": "Acme", "category": "Salary", "transactions": 1, "amount": 2200.00},
                    {"merchant": "Side Gig", "category": "Salary", "transactions": 1, "amount": 250.00}]"#
            )
        );
    }

    #[test]
    fn spending_shows_the_recurring_part_of_each_category() {
        let shown = household().run(&["spending", "--from", "2026-04", "--on", ON]);
        let categories = shown["categories"].as_array().unwrap();
        assert_eq!(categories.len(), 1);
        assert_eq!(
            categories[0]["by_month"]["2026-04"],
            json!({"total": 95.49, "recurring": 15.49})
        );
    }

    #[test]
    fn status_reminds_about_stale_uncategorized_and_overdue() {
        let household = household();
        let kinds = |on: &str| -> Vec<Value> {
            household.run(&["status", "--on", on])["reminders"]
                .as_array()
                .unwrap()
                .iter()
                .map(|reminder| reminder["kind"].clone())
                .collect()
        };
        assert_eq!(kinds(ON), [json!("uncategorized")]);
        assert_eq!(
            kinds("2026-07-20"),
            [
                json!("transactions"),
                json!("uncategorized"),
                json!("recurring-overdue")
            ]
        );
    }
}
