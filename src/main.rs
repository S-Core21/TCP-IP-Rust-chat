use tokio::{
    net::TcpListener,
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    sync::broadcast,
};
use colored::*;

#[tokio::main]
async fn main() {
    // 1. Start the server on localhost port 8080
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    
    // 2. Create a "Broadcast Channel"
    // This allows us to send a message once and have it reach ALL clients.
    let (tx, _rx) = broadcast::channel::<String>(10);

    println!("{}", "--- 💬 RUSTY-CHAT SERVER STARTED ---".bold().green());
    println!("Listening on: {}", "127.0.0.1:8080".cyan());

    loop {
        // 3. Wait for a new connection
        let (mut socket, addr) = listener.accept().await.unwrap();
        let tx = tx.clone();
        let mut rx = tx.subscribe();

        println!("{} New user joined: {}", "👤".yellow(), addr);

        // 4. Spawn a task for this specific user
        tokio::spawn(async move {
            let (reader, mut writer) = socket.split();
            let mut reader = BufReader::new(reader);
            let mut line = String::new();

            loop {
                tokio::select! {
                    // Handle incoming messages FROM this user
                    result = reader.read_line(&mut line) => {
                        if result.unwrap() == 0 { break; } // Connection closed
                        
                        let msg = line.clone();
                        println!("{} {}: {}", "📩".blue(), addr, msg.trim());
                        
                        // Send the message to everyone else
                        let _ = tx.send(format!("{}: {}", addr, msg));
                        line.clear();
                    }
                    // Handle messages sent TO this user from others
                    result = rx.recv() => {
                        let msg = result.unwrap();
                        let _ = writer.write_all(msg.as_bytes()).await;
                    }
                }
            }
            println!("{} User disconnected: {}", "🚫".red(), addr);
        });
    }
}