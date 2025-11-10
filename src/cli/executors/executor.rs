use anyhow::Result;

use crate::{
    cli::{commands::manager::CommandManager, shell::builder::IterationCondition},
    datasource::catalog::{Catalog, Row},
    parser::sql::{Projection, Query, parse_query},
};

#[derive(thiserror::Error, Debug)]
pub enum ReplError {
    #[error("Erreur de parsing ou d'exécution SQL : {0}")]
    QueryError(String),

    #[error("Erreur interne : {0}")]
    InternalError(String),
}

pub struct InternalContext<'a> {
    pub manager: &'a CommandManager,
    pub catalog: &'a mut Catalog,
}

pub struct InternalExecutor<'a> {
    pub context: InternalContext<'a>,
}

impl<'a> InternalExecutor<'a> {
    pub fn new(manager: &'a CommandManager, catalog: &'a mut Catalog) -> Self {
        Self {
            context: InternalContext {
                manager: manager,
                catalog: catalog,
            },
        }
    }

    pub async fn evaluate(&mut self, input: &str) -> Result<IterationCondition> {
        let command_str = input.trim_start_matches(".").trim();

        if command_str.is_empty() {
            return Ok(IterationCondition::CONTINUE);
        }

        let mut parts = command_str.split_whitespace();
        let name = parts.next().unwrap();
        let args: Vec<&str> = parts.collect();

        if let Some(command) = self.context.manager.get(name) {
            command.run(&mut self.context, &args)
        } else {
            eprintln!("Commande inconnue : {} !", name);
            Ok(IterationCondition::CONTINUE)
        }
    }
}

pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

pub trait Output {
    fn render_table(&mut self, result: &QueryResult) -> anyhow::Result<()>;
}

pub struct SqlExecutor {}

impl SqlExecutor {
    pub async fn eval(
        &mut self,
        catalog: &mut Catalog,
        sql: &str,
    ) -> anyhow::Result<IterationCondition> {
        let query = parse_query(sql)?;
        let result = self.execute(&query, catalog)?;
        Ok(IterationCondition::CONTINUE)
    }

    fn execute(&self, query: &Query, catalog: &mut Catalog) -> Result<()> {
        Ok(())
    }
}
