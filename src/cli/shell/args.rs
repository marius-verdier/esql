use clap::Parser;

const DEFAULT_URL: &str = "";

#[derive(Parser)]
pub struct ShellArgs {
    #[arg(short, long, default_value=DEFAULT_URL)]
    pub url: String,
}

impl Default for ShellArgs {
    fn default() -> Self {
        ShellArgs {
            url: DEFAULT_URL.to_string(),
        }
    }
}
