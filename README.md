💬 Rusty-Chat
A high-concurrency, asynchronous TCP chat application built with Rust and the Tokio runtime. This project features a central broadcast server and a dedicated client-side binary capable of full-duplex communication.

🚀 Key Features
Multi-Client Support: Handles dozens of simultaneous connections using non-blocking I/O.

Asynchronous Broadcasting: Uses tokio::sync::broadcast to distribute messages across all active sockets with minimal latency.

Full-Duplex UI: The client utilizes task-spawning to listen for server messages and accept user input simultaneously.

Memory Safe Concurrency: Leverages Rust's into_split() to safely share TCP stream halves across thread boundaries without risking data races.

Component,Library,Purpose
Runtime,Tokio,Asynchronous task scheduling and I/O
Networking,TCP/IP,Low-level socket communication
Concurrency,Broadcast Channels,Many-to-many message distribution
Terminal UI,Colored,Enhancing CLI readability

📦 Project Structure
Unlike standard projects, this repo contains two separate executables:

src/main.rs: The Server logic that manages the broadcast channel.

src/bin/client.rs: The Client logic used by users to connect.

🚦 How to Run
1. Start the Server
cargo run --bin rusty_chat
2. Launch Clients
Open multiple terminal tabs and run the following in each:
cargo run --bin client