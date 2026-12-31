mod changes;
pub mod detect;
pub mod link;
pub mod payments;
pub mod schedule;

use serde_json::Value;

use crate::command::{Command, Context, Field, Handler, Input, Kind};
use crate::error::Result;
use crate::on;
use schedule::FREQUENCIES;

const STATUSES: &[&str] = &["active", "ended", "dismissed"];

pub fn list(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let on = on::day(context, input);
    let status = input.text("status").unwrap_or("active");
    let found = match status {
        "all" => payments::load(conn, payments::SHOWN, &[])?,
        _ => payments::load(
            conn,
            &format!("{} AND status = ?1", payments::SHOWN),
            &[status],
        )?,
    };
    let described = found
        .iter()
        .map(|payment| payments::describe(conn, payment, on))
        .collect::<Result<_>>()?;
    Ok(Value::Array(described))
}

fn detect(context: &Context, input: &Input) -> Result<Value> {
    let conn = context.conn;
    let on = on::day(context, input);
    let found = detect::candidates(conn, on)?;
    Ok(Value::Array(
        found.iter().map(detect::Candidate::describe).collect(),
    ))
}

fn transactions_field() -> Field {
    Field::positional(
        "transactions",
        Kind::Ids,
        "Transaction ids, separated by spaces or commas.",
    )
}

pub fn commands() -> Vec<Command> {
    vec![
        Command::new(
            "recurring",
            "List recurring payments (bills and subscriptions) with each one's amount, monthly cost, last charge, next expected charge and whether it's overdue. To show it to a person, draw it with `beka render recurring`.",
            Handler::Read(Box::new(list)),
        )
        .keywords(&[
            "bills", "subscriptions", "overdue", "due", "late", "monthly", "upcoming", "next",
            "charge", "autopay",
        ])
        .field(Field::flag(
            "status",
            Kind::Choice(&["active", "ended", "dismissed", "all"]),
            "Which payments to list; active when left out.",
        ))
        .field(on::field()),
        Command::new(
            "recurring detect",
            "Find charges that repeat on a schedule but aren't recurring payments yet. Nothing is saved; add the real ones with recurring add.",
            Handler::Read(Box::new(detect)),
        )
        .keywords(&[
            "find", "suggest", "subscriptions", "bills", "repeating", "candidates", "discover",
        ])
        .field(on::field()),
        Command::new(
            "recurring add",
            "Add a recurring payment for a merchant that charges on a schedule, then link its charges.",
            Handler::Write(Box::new(changes::add)),
        )
        .keywords(&["subscription", "bill", "new", "track", "confirm", "create"])
        .field(
            Field::flag(
                "merchant",
                Kind::Text,
                "The merchant name its charges carry, compared ignoring case.",
            )
            .required(),
        )
        .field(Field::flag(
            "name",
            Kind::Text,
            "What to call it; the merchant when left out.",
        ))
        .field(
            Field::flag(
                "frequency",
                Kind::Choice(&FREQUENCIES),
                "How often it charges.",
            )
            .required(),
        )
        .field(Field::flag(
            "match-mode",
            Kind::Choice(&["any", "near"]),
            "any links every charge from the merchant; near links only charges within 25% of --amount. any when left out.",
        ))
        .field(Field::flag(
            "amount",
            Kind::Money,
            "The usual charge in dollars; shown until a charge is linked, and needed for near matching.",
        ))
        .field(Field::flag(
            "amount-mode",
            Kind::Choice(&["latest", "average"]),
            "Show the latest charge, or the average over the past year; chosen from how much the charges vary when left out.",
        ))
        .field(Field::flag(
            "anchor",
            Kind::Date,
            "A day it charges, to expect the next charge before any is linked.",
        ))
        .field(Field::flag(
            "category",
            Kind::Reference("categories"),
            "Its category, by id or name, shown until a charge is linked.",
        ))
        .field(Field::flag(
            "account",
            Kind::Reference("accounts"),
            "The account it charges, by id or name, shown until a charge is linked.",
        )),
        Command::new(
            "recurring set-status",
            "Mark a recurring payment active, ended (cancelled, kept for history) or dismissed (not recurring; its charges are unlinked). Setting it active again also confirms it's still charging.",
            Handler::Write(Box::new(changes::set_status)),
        )
        .keywords(&[
            "cancel", "cancelled", "end", "stop", "dismiss", "restart", "resume", "subscription",
            "mark", "still",
        ])
        .field(Field::positional(
            "payment",
            Kind::Text,
            "The recurring payment, by id, name or merchant.",
        ))
        .field(Field::positional(
            "status",
            Kind::Choice(STATUSES),
            "active, ended or dismissed.",
        )),
        Command::new(
            "recurring link",
            "Link transactions to a recurring payment as its charges.",
            Handler::Write(Box::new(changes::link)),
        )
        .keywords(&["flag", "mark", "charge", "attach", "assign"])
        .field(transactions_field())
        .field(
            Field::flag(
                "to",
                Kind::Text,
                "The recurring payment, by id, name or merchant.",
            )
            .required(),
        ),
        Command::new(
            "recurring unlink",
            "Unlink transactions from their recurring payment and remember they aren't recurring, so they're never linked or suggested again.",
            Handler::Write(Box::new(changes::unlink)),
        )
        .keywords(&["unflag", "not", "detach", "remove", "mistake", "one-off"])
        .field(transactions_field()),
    ]
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::household::Household;

    const ON: &str = "2026-05-10";

    fn netflix() -> Household {
        let household = Household::with_checking();
        household.import(
            &[
                "2026-02-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-03-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-04-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
                "2026-05-05,Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking",
            ],
            ON,
        );
        household
    }

    fn detected(household: &Household) -> Vec<Value> {
        let found = household.run(&["recurring", "detect", "--on", ON]);
        found
            .as_array()
            .unwrap()
            .iter()
            .map(|candidate| candidate["merchant"].clone())
            .collect()
    }

    fn charges(household: &Household) -> Value {
        household.run(&["recurring", "--status", "all", "--on", ON])[0]["charges"].clone()
    }

    #[test]
    fn detects_without_storing_and_skips_dismissed_payments() {
        let household = netflix();
        assert_eq!(detected(&household), [json!("Netflix")]);
        assert_eq!(household.run(&["recurring", "--status", "all"]), json!([]));
        let added = household.run(&[
            "recurring",
            "add",
            "--merchant",
            "Netflix",
            "--frequency",
            "monthly",
        ]);
        assert_eq!(
            (added["charges"].clone(), added["amount"].clone()),
            (json!(4), json!(15.49))
        );
        assert!(detected(&household).is_empty());
        household.run(&["recurring", "set-status", "Netflix", "dismissed"]);
        assert_eq!(charges(&household), 0);
        assert!(detected(&household).is_empty());
    }

    #[test]
    fn shows_the_next_charge_and_whether_it_is_overdue() {
        let household = netflix();
        household.run(&[
            "recurring",
            "add",
            "--merchant",
            "Netflix",
            "--frequency",
            "monthly",
        ]);
        let on_time = &household.run(&["recurring", "--on", ON])[0];
        assert_eq!(
            (
                on_time["last_charge"].clone(),
                on_time["next_charge"].clone(),
                on_time["overdue"].clone()
            ),
            (json!("2026-05-05"), json!("2026-06-05"), json!(false))
        );
        let late = &household.run(&["recurring", "--on", "2026-07-20"])[0];
        assert_eq!(late["overdue"], true);
        household.run(&["recurring", "set-status", "Netflix", "ended"]);
        assert_eq!(
            household.run(&["recurring", "--on", "2026-07-20"]),
            json!([])
        );
        let ended = &household.run(&["recurring", "--status", "ended", "--on", "2026-07-20"])[0];
        assert_eq!(
            (ended["next_charge"].clone(), ended["overdue"].clone()),
            (Value::Null, json!(false))
        );
    }

    #[test]
    fn unlinked_charges_stay_unlinked() {
        let household = netflix();
        household.run(&[
            "recurring",
            "add",
            "--merchant",
            "Netflix",
            "--frequency",
            "monthly",
        ]);
        assert_eq!(
            household.run(&["recurring", "unlink", "1", "2"])["unlinked"],
            json!([1, 2])
        );
        household.run(&["recurring", "set-status", "Netflix", "active"]);
        assert_eq!(charges(&household), 2);
        let linked = household.run(&["recurring", "link", "1", "2", "--to", "Netflix"]);
        assert_eq!(linked["linked"], json!([1, 2]));
        household.run(&["recurring", "unlink", "1"]);
        household.run(&["recurring", "link", "--to", "Netflix", "1"]);
        assert_eq!(charges(&household), 4);
    }

    #[test]
    fn refuses_links_a_payment_cannot_have() {
        let household = netflix();
        household.import(
            &["2026-05-01,Employer,PAYROLL,2000.00,Uncategorized,Checking"],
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
        let (code, _) = household.fail(&["recurring", "link", "5", "--to", "Netflix"]);
        assert_eq!(code, 1);
        household.run(&["recurring", "set-status", "Netflix", "dismissed"]);
        let (code, _) = household.fail(&["recurring", "link", "1", "--to", "Netflix"]);
        assert_eq!(code, 1);
    }
}
