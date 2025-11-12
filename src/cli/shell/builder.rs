use crate::{
    cli::{
        commands::manager::CommandManager,
        executors::executor::{InternalContext, InternalExecutor, ReplError, SqlExecutor},
        helper::ESQLHelper,
        shell::args::ShellArgs,
        ui::{get_prompt, print_error},
    },
    datasource::catalog::Catalog,
};
use anyhow::Result;
use rustyline::{DefaultEditor, Editor, error::ReadlineError, history::FileHistory};

pub enum IterationCondition {
    CONTINUE,
    EXIT(i32),
}

pub enum InstructionType {
    COMMAND,
    QUERY,
}

#[derive(Default)]
pub struct ShellBuilder {
    pub shell: Shell,
}

impl ShellBuilder {
    #[must_use]
    pub fn set_manager(mut self, manager: CommandManager) -> Self {
        self.shell.manager = manager;
        self
    }
    #[must_use]
    pub fn build(self) -> Shell {
        self.shell
    }
}

#[derive(Default)]
pub struct Shell {
    pub manager: CommandManager,
    pub catalog: Catalog,
}

impl Shell {
    pub async fn exec(&mut self, args: &ShellArgs) -> Result<i32> {
        let connection = "csv://test.csv";
        let exit_code = self.repl(connection).await?;

        Ok(1)
    }

    pub async fn eval(&mut self, input: &str) -> Result<IterationCondition> {
        let instruction_type = match input.starts_with(".") {
            true => InstructionType::COMMAND,
            false => InstructionType::QUERY,
        };

        let mut internal_executor = InternalExecutor {
            context: InternalContext {
                manager: &self.manager,
                catalog: &mut self.catalog,
            },
        };

        let mut sql_executor = SqlExecutor {};

        let iteration_condition = match instruction_type {
            InstructionType::COMMAND => internal_executor.evaluate(input).await,
            InstructionType::QUERY => sql_executor.eval(&mut self.catalog, input).await,
        };

        iteration_condition
    }

    pub async fn handle_query(&mut self, input: &str) -> Result<()> {
        println!("Query: {:?}", input);
        Ok(())
    }

    pub async fn handle_internal(&mut self, input: &str) -> Result<()> {
        println!("Internal: {:?}", input);
        Ok(())
    }

    pub async fn repl(&mut self, con: &'static str) -> Result<i32> {
        let commands: Vec<String> = self
            .manager
            .iter()
            .map(|c| format!(".{}", c.name()))
            .collect();

        let helper = ESQLHelper::new(commands);

        let mut editor: Editor<ESQLHelper, FileHistory> = Editor::new()?;
        editor.set_helper(Some(helper));

        let prompt = get_prompt();
        loop {
            let line = editor.readline(&prompt);
            let iteration_condition = match line {
                Ok(input) => {
                    let input = input.trim();

                    editor.add_history_entry(input);

                    let iteration_condition = match self.eval(input).await {
                        Ok(IterationCondition::CONTINUE) => IterationCondition::CONTINUE,
                        Ok(IterationCondition::EXIT(err_code)) => {
                            IterationCondition::EXIT(err_code)
                        }
                        Err(e) => {
                            if let Some(repl_err) = e.downcast_ref::<ReplError>() {
                                match repl_err {
                                    ReplError::QueryError(msg) => {
                                        print_error(msg);
                                        IterationCondition::CONTINUE // on reste dans le shell
                                    }
                                    ReplError::InternalError(msg) => {
                                        print_error(msg);
                                        IterationCondition::EXIT(1) // on quitte
                                    }
                                }
                            } else {
                                // Erreur inattendue, on quitte
                                print_error("Unexpected");
                                IterationCondition::EXIT(1)
                            }
                        }
                    };

                    iteration_condition
                }
                Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                    IterationCondition::EXIT(0)
                }
                Err(e) => {
                    eprintln!("Erreur REPL: {:?}", e);
                    IterationCondition::EXIT(1)
                }
            };

            if let IterationCondition::EXIT(code) = iteration_condition {
                return Ok(code);
            }
        }
    }
}
