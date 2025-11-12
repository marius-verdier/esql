use nu_ansi_term::Color::LightGreen;
use std::borrow::Cow;

use rustyline::{
    Helper,
    completion::{Completer, Pair},
    highlight::Highlighter,
    hint::Hinter,
    validate::Validator,
};

pub struct ESQLHelper {
    internal_commands: Vec<String>,
}

impl ESQLHelper {
    pub fn new(commands: Vec<String>) -> Self {
        Self {
            internal_commands: commands,
        }
    }
}

impl Helper for ESQLHelper {}
impl Validator for ESQLHelper {}
impl Hinter for ESQLHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, ctx: &rustyline::Context<'_>) -> Option<Self::Hint> {
        if pos != line.len() {
            return None;
        }

        let trimmed = line.trim_start();

        if !trimmed.starts_with(".") {
            // No hinter for sql yet
            return None;
        }

        if trimmed.contains(" ") {
            return None;
        }

        let start = trimmed
            .rfind(|c: char| c.is_whitespace())
            .map_or(0, |i| i + 1);
        let word = &trimmed[start..];

        let candidate = self
            .internal_commands
            .iter()
            .find(|cmd| cmd.starts_with(word))?;
        if candidate == word {
            return None;
        }

        let suffix = &candidate[word.len()..];
        Some(suffix.to_string())
    }
}

impl Completer for ESQLHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let prefix = &line[..pos];

        if !prefix.trim_start().starts_with(".") {
            // No completer for sql yet
            return Ok((pos, Vec::new()));
        }

        let start = prefix
            .rfind(|c: char| c.is_whitespace())
            .map_or(0, |i| i + 1);
        let word = &line[start..pos];

        let mut candidates = Vec::new();
        for command in &self.internal_commands {
            let name: &str = command.as_str();
            if name.starts_with(word) {
                candidates.push(Pair {
                    display: name.to_string(),
                    replacement: name.to_string(),
                });
            }
        }
        Ok((start, candidates))
    }
}

impl Highlighter for ESQLHelper {
    fn highlight<'l>(&self, line: &'l str, pos: usize) -> std::borrow::Cow<'l, str> {
        let trimmed = line.trim_start();

        if !trimmed.starts_with(".") {
            return Cow::Borrowed(line);
        }

        let leading_spaces = line.len() - trimmed.len();
        let (command, rest) = match trimmed.split_once(" ") {
            Some((cmd, rest)) => (cmd, Some(rest)),
            None => (trimmed, None),
        };

        let colored = LightGreen.paint(command).to_string();

        let result = if let Some(rest) = rest {
            format!("{}{} {}", " ".repeat(leading_spaces), colored, rest)
        } else {
            format!("{}{}", " ".repeat(leading_spaces), colored)
        };

        Cow::Owned(result)
    }
}
