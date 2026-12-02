mod apply;
mod guide;
mod rows;

use crate::command::{Command, Field, Handler, Kind};

pub fn commands() -> Vec<Command> {
    vec![
        Command::new(
            "import",
            "Import transactions from a CSV file (date, merchant, description, amount, category, account). Rows already stored are skipped; afterwards it links recurring payments and lists charges that look recurring. Use --dry-run to preview.",
            Handler::Write(Box::new(apply::import)),
        )
        .keywords(&[
            "upload", "csv", "bank", "statement", "export", "file", "load", "transactions",
            "duplicates",
        ])
        .field(Field::positional(
            "csv",
            Kind::Text,
            "The CSV file to import.",
        ))
        .field(Field::flag(
            "on",
            Kind::Date,
            "The day to judge recurring candidates from instead of today.",
        )),
        Command::new(
            "import guide",
            "Print instructions for preparing a CSV for import: the columns, the rules, the categories, the accounts and how each merchant has been categorized before.",
            Handler::Read(Box::new(guide::guide)),
        )
        .keywords(&[
            "instructions", "format", "prepare", "csv", "categorize", "columns", "how", "bank",
        ]),
        Command::new(
            "import list",
            "List past imports with their account, file, counts and the dates their transactions span.",
            Handler::Read(Box::new(apply::list)),
        )
        .keywords(&["history", "uploads", "imported", "files"]),
        Command::new(
            "import undo",
            "Undo an import, deleting the transactions it added.",
            Handler::Write(Box::new(apply::undo)),
        )
        .keywords(&["revert", "reverse", "delete", "remove", "mistake", "rollback"])
        .field(Field::positional(
            "id",
            Kind::Integer,
            "The import's id, from beka import list.",
        ))
        .destructive(),
    ]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::household::Household;

    const NETFLIX: &str = "Netflix,NETFLIX.COM,-15.49,Uncategorized,Checking";

    #[test]
    fn reads_slashed_dates_and_keeps_repeats_inside_one_file() {
        let household = Household::with_checking();
        let rows = [
            format!("3/5/2026,{NETFLIX}"),
            format!("2026-04-05,{NETFLIX}"),
            format!("2026-04-05,{NETFLIX}"),
        ];
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let imported = household.import(&rows, "2026-04-10");
        assert_eq!(
            (imported["added"].clone(), imported["skipped"].clone()),
            (json!(3), json!(0))
        );
        let dates = household.run(&["sql", "SELECT date FROM transactions ORDER BY id"]);
        assert_eq!(
            dates,
            json!([{"date": "2026-03-05"}, {"date": "2026-04-05"}, {"date": "2026-04-05"}])
        );
        let again = household.import(&rows, "2026-04-10");
        assert_eq!(
            (again["added"].clone(), again["skipped"].clone()),
            (json!(0), json!(3))
        );
    }

    #[test]
    fn rejects_a_file_with_problems_and_says_which_lines() {
        let household = Household::with_checking();
        let path = household.db.with_file_name("notes.csv");
        std::fs::write(
            &path,
            "date,merchant,description,amount,category,account,notes\n\
             2026-04-05,Netflix,NETFLIX,-15.49,Uncategorized,Checking,\n\
             2026-04-06,Netflix,NETFLIX,-15.49,Uncategorized,Checking,annual plan\n\
             2026-13-01,Netflix,NETFLIX,abc,Uncategorized,Savings,\n",
        )
        .unwrap();
        let (code, message) = household.fail(&["import", path.to_str().unwrap()]);
        assert_eq!(code, 1);
        assert_eq!(
            message,
            "Nothing was imported because the file has problems: \
             line 3: it has notes, which transactions no longer keep; leave the notes column empty and save anything worth keeping with beka notes add; \
             line 4: \"2026-13-01\" isn't a date like 2026-11-06; \
             line 4: \"abc\" isn't an amount like -12.34; \
             line 4: there's no account named \"Savings\"."
        );
        assert_eq!(
            household.run(&["sql", "SELECT count(*) AS n FROM transactions"]),
            json!([{"n": 0}])
        );
    }

    #[test]
    fn lists_and_undoes_imports() {
        let household = Household::with_checking();
        let row = format!("2026-04-05,{NETFLIX}");
        household.import(&[&row], "2026-04-10");
        let imports = household.run(&["import", "list"]);
        assert_eq!(imports[0]["remaining"], 1);
        let id = imports[0]["id"].to_string();
        assert_eq!(household.fail(&["import", "undo", &id]).0, 2);
        let undone = household.run(&["import", "undo", &id, "--force"]);
        assert_eq!(undone["deleted_transactions"], 1);
        assert_eq!(household.run(&["import", "list"]), json!([]));
    }

    #[test]
    fn guides_the_agent_preparing_a_file() {
        let household = Household::with_checking();
        let row = format!("2026-04-05,{NETFLIX}");
        household.import(&[&row], "2026-04-10");
        let guide = household.run(&["import", "guide"]);
        assert_eq!(
            guide["accounts"],
            json!([{"name": "Checking", "kind": "checking"}])
        );
        assert_eq!(guide["merchants"][0]["merchant"], "Netflix");
        assert_eq!(
            guide["merchants"][0]["categories"][0]["name"],
            "Uncategorized"
        );
    }
}
