use std::fmt::Display;
use serde::Deserialize;
use clap::{Parser, Subcommand};
use reqwest::blocking::Client;

#[derive(Deserialize)]
struct Joke {
    id: String,
    joke: String,
}

impl Joke {
    fn get(client: & Client) -> Joke {
        client
            .get("https://icanhazdadjoke.com/")
            .header("User-Agent", "Rust_MorningMotivator")
            .header("Accept", "application/json")
            .send()
            .expect("Failed to fetch a joke")
            .json()
            .expect("Failed to parse the joke")
    }
}
impl Display for Joke {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.joke.clone())
    }
}

#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "quoteText")]
    text: String,
    #[serde(rename = "quoteAuthor")]
    author: String,
}

impl Quote {
    fn get(client: &Client) -> Quote {
        let mut quote: Quote = client
            .get("https://api.forismatic.com/api/1.0/?method=getQuote&format=json&lang=en")
            .header("User-Agent", "Rust_MorningMotivator")
            .header("Accept", "application/json")
            .send()
            .expect("Failed to fetch a quote")
            .json()
            .expect("Failed to parse the quote");

        if quote.author.len() == 0 {
            quote.author = "Anonymous".to_string();
        }

        quote
    }
}
impl Display for Quote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n    By {}", self.text, self.author)
    }
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Get just a quote
    Quote,
    /// Get just a joke
    Joke
}

fn main() {
    let cli = Cli::parse();
    let client = Client::new();

    match cli.command {
        Some(Commands::Quote) => print_quote(&client),
        Some(Commands::Joke) => print_joke(&client),
        None => print_morning(&client)
    }
}

fn print_quote(client: & Client) {
    let q = Quote::get(& client);
    println!("Here's a quote:");
    println!("{}", q);
}

fn print_joke(client: & Client) {
    let j = Joke::get(& client);
    println!("Here's a joke:");
    println!("{}", j);
}

fn print_morning(client: & Client) {
    println!("Good Morning!");
    println!("To get started with your day...");
    print_joke(&client);
    println!();
    print_quote(&client);
}
