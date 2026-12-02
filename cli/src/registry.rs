use crate::command::Command;
use crate::records::{self, tables};
use crate::{
    convert, import, init, notes, recategorize, recurring, render, schema, search, sql, views,
};

pub fn commands() -> Vec<Command> {
    let mut all = vec![
        search::command(),
        schema::command(),
        init::command(),
        sql::command(),
        convert::command(),
    ];
    for table in tables::ALL {
        all.extend(records::commands(table));
        if table.name == tables::NOTES.name {
            all.push(notes::search_command());
        }
    }
    all.extend(import::commands());
    all.push(recategorize::command());
    all.extend(recurring::commands());
    all.extend(views::commands());
    all.push(render::command());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn names_are_unique_and_at_most_two_words() {
        let commands = commands();
        let names: HashSet<&str> = commands
            .iter()
            .map(|command| command.name.as_str())
            .collect();
        assert_eq!(names.len(), commands.len());
        assert!(
            commands
                .iter()
                .all(|command| command.name.split(' ').count() <= 2)
        );
    }

    #[test]
    fn every_write_can_dry_run_and_every_delete_needs_force() {
        for command in commands() {
            let fields: Vec<String> = command
                .all_fields()
                .into_iter()
                .map(|field| field.name)
                .collect();
            assert_eq!(
                fields.contains(&"dry-run".to_string()),
                command.writes(),
                "{}",
                command.name
            );
            assert_eq!(
                fields.contains(&"force".to_string()),
                command.name.ends_with(" rm")
                    || ["import undo", "render"].contains(&command.name.as_str()),
                "{}",
                command.name
            );
        }
    }

    #[test]
    fn every_command_builds_valid_flags() {
        crate::cli::tree(&commands()).debug_assert();
    }
}
