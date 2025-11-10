use anyhow::{Result, anyhow};
use sqlparser::{dialect::GenericDialect, parser::Parser};

use crate::cli::executors::executor::ReplError;

pub struct Query {
    pub projection: Projection,
    pub from: String,
    pub selection: Option<Expr>,
    pub limit: Option<usize>,
}

pub enum Projection {
    All,
    Columns(Vec<String>),
}

pub enum Expr {
    Eq(String, Literal),
}

pub enum Literal {
    String(String),
    Number(f64),
}

pub fn parse_query(sql_query: &str) -> Result<Query> {
    let dialect = GenericDialect {};
    let statements = Parser::parse_sql(&dialect, sql_query)
        .map_err(|e| ReplError::QueryError(format!("Erreur SQL: {e}")))?;

    let stmt = statements
        .into_iter()
        .next()
        .ok_or_else(|| ReplError::QueryError("Aucune requête trouvée !".into()));

    match stmt {
        _ => Err(ReplError::QueryError(format!("Query envoyée: {:?}", stmt)).into()),
    }
}
