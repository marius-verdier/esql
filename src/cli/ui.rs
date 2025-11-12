use nu_ansi_term::Color::{Blue, Green, LightRed, Yellow};

pub fn print_welcome_banner(version: &str) {
    println!("{} v.{}", Blue.bold().paint("esql"), Yellow.paint(version));
    println!("{} .help for help, .quit to quit.", Green.paint("Type"),);
}

pub fn get_prompt() -> String {
    format!("{} {} ", Blue.bold().paint("esql"), LightRed.paint("❯"))
}

pub fn print_error(error: &str) {
    println!("{} {}", LightRed.bold().paint("error:"), error);
    println!("")
}
