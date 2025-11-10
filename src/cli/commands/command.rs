use std::path::PathBuf;

use anyhow::{Result, anyhow};

use crate::{
    cli::{
        executors::executor::{InternalContext, ReplError},
        shell::builder::IterationCondition,
    },
    datasource::catalog::{CSVDataSource, InMemoryTable},
};

pub trait Command {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn run(&self, context: &mut InternalContext, args: &[&str]) -> Result<IterationCondition>;
}

pub struct HelpCommand {}

impl Command for HelpCommand {
    fn name(&self) -> &'static str {
        "help"
    }

    fn description(&self) -> &'static str {
        "Affiche la liste des commandes internes"
    }

    fn run(&self, context: &mut InternalContext, args: &[&str]) -> Result<IterationCondition> {
        println!("Liste des commandes disponibles :");
        let commands = context.manager.iter();

        for cmd in commands {
            println!("{} - {}", cmd.name(), cmd.description());
        }

        Ok(IterationCondition::CONTINUE)
    }
}

pub struct LoadCommand {}

impl Command for LoadCommand {
    fn name(&self) -> &'static str {
        "load"
    }

    fn description(&self) -> &'static str {
        "Charge une source de données : .load <alias> <url> (ex: .load users csv://users.csv)"
    }

    fn run(&self, context: &mut InternalContext, args: &[&str]) -> Result<IterationCondition> {
        if args.len() != 2 {
            eprintln!("Usage: .load <alias> <url>");
            eprintln!("ex: .load users csv://users.csv");
            return Ok(IterationCondition::CONTINUE);
        }

        let alias = args[0];
        let url = args[1];

        let (scheme, p) = url
            .split_once("://")
            .ok_or_else(|| ReplError::InternalError("URL invalide".into()))?;

        match scheme {
            "csv" => {
                let path = PathBuf::from(p);

                if !path.exists() {
                    eprintln!("Fichier csv introuvable à {:?}", path);
                    return Ok(IterationCondition::CONTINUE);
                }

                println!("Fichier en chargement....");

                context.catalog.register(
                    alias,
                    CSVDataSource {
                        path: path,
                        table: InMemoryTable {
                            rows: Vec::new(),
                            columns: Vec::new(),
                        },
                    },
                );

                Ok(IterationCondition::CONTINUE)
            }
            _ => {
                eprintln!("Schema {} non supporté pour le moment", scheme);
                Ok(IterationCondition::CONTINUE)
            }
        }
    }
}
