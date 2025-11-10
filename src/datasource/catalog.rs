use std::{collections::HashMap, path::PathBuf};

use anyhow::Result;

pub type Row = Vec<String>;

#[derive(Clone)]
pub struct InMemoryTable {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

pub trait DataSource {
    fn name(&self) -> &str;
    fn scan(&self) -> Result<Box<dyn Iterator<Item = Row> + '_>>;
    fn columns(&self) -> &[String];
}

pub struct CSVDataSource {
    pub path: PathBuf,
    pub table: InMemoryTable,
}

impl DataSource for CSVDataSource {
    fn name(&self) -> &str {
        "CSV"
    }

    fn columns(&self) -> &[String] {
        &self.table.columns
    }

    fn scan(&self) -> anyhow::Result<Box<dyn Iterator<Item = Row> + '_>> {
        Ok(Box::new(self.table.rows.clone().into_iter()))
    }
}

#[derive(Default)]
pub struct Catalog {
    tables: HashMap<String, Box<dyn DataSource>>,
}

impl Catalog {
    pub fn register<S>(&mut self, alias: impl Into<String>, source: S)
    where
        S: DataSource + 'static,
    {
        self.tables.insert(alias.into(), Box::new(source));
    }

    pub fn get(&mut self, alias: &str) -> Option<&dyn DataSource> {
        self.tables.get(alias).map(|s| s.as_ref())
    }
}
