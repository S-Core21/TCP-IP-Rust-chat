use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use colored::*;

#[tokio::main]
async fn main() -> io::Result<()> {
    let address = "127.0.0.1:8080";
    let stream = TcpStream::connect(address).await?; // removed mut here
    
    println!("{} Connected to the server at {}", "✔".green(), address.cyan());
    println!("{}", "Type your message and press Enter (Ctrl+C to quit)".white().dimmed());

    // FIX: Use into_split() to get owned halves that can be moved into tasks
    let (reader, mut writer) = stream.into_split();

    // Handle server messages (Reading)
    tokio::spawn(async move {
        let mut server_reader = BufReader::new(reader);
        let mut line = String::new();
        loop {
            line.clear();
            // Using .await here is safe because this task owns the reader
            if server_reader.read_line(&mut line).await.unwrap() == 0 {
                println!("{}", "\nDisconnected from server.".red());
                std::process::exit(0);
            }
            print!("\r{}", " ".repeat(50)); 
            println!("\r{} {}", "📩".blue(), line.trim());
            print!("{} ", ">".yellow());
            let _ = io::stdout().flush().await;
        }
    });

    // Handle user input (Writing)
    let mut stdin_reader = BufReader::new(io::stdin());
    let mut input = String::new();
    loop {
        print!("{} ", ">".yellow());
        let _ = io::stdout().flush().await;
        
        input.clear();
        stdin_reader.read_line(&mut input).await?;
        
        if !input.trim().is_empty() {
            // Write to the server
            writer.write_all(input.as_bytes()).await?;
        }
    }
}