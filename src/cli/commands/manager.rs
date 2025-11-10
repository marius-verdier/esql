use std::collections::HashMap;

use crate::cli::commands::command::{Command, HelpCommand, LoadCommand};

#[derive(Default)]
pub struct CommandManager {
    commands: HashMap<&'static str, Box<dyn Command>>,
}

impl CommandManager {
    pub fn new() -> Self {
        let mut commands: HashMap<&'static str, Box<dyn Command>> = HashMap::new();

        commands.insert("help", Box::new(HelpCommand {}));
        commands.insert("load", Box::new(LoadCommand {}));
        Self { commands }
    }

    pub fn get(&self, name: &str) -> Option<&dyn Command> {
        self.commands.get(name).map(|c| c.as_ref())
    }

    pub fn iter(&self) -> impl Iterator<Item = &dyn Command> {
        self.commands.values().map(|c| c.as_ref())
    }
}
