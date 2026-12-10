//
// A tiny line-based TCP game server. It owns one resource, a game Room with
// a capacity limit, and changes it based on commands from clients.
//
// Protocol (one command per line, one response line back):
//   JOIN <name>   add a player if there is space and the name is free
//   LEAVE <name>  remove a player
//   STATUS        report occupancy and who is in the room

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const ADDR: &str = "127.0.0.1:8080";
const CAPACITY: usize = 4;

/// The server's core resource.
struct Room {
    capacity: usize,
    players: Vec<String>,
}

impl Room {
    fn new(capacity: usize) -> Self {
        Room {
            capacity,
            players: Vec::new(),
        }
    }

    /// Applies one command to the room using the domain rules and returns
    /// the response text to send back to the client.
    fn handle_command(&mut self, line: &str) -> String {
        let mut parts = line.split_whitespace();
        let command = parts.next().map(|c| c.to_uppercase());
        let arg = parts.next();

        match (command.as_deref(), arg) {
            (Some("JOIN"), Some(name)) => {
                if self.players.len() >= self.capacity {
                    format!("ERR room full ({}/{})", self.players.len(), self.capacity)
                } else if self.players.iter().any(|p| p.as_str() == name) {
                    format!("ERR name '{name}' already in room")
                } else {
                    self.players.push(name.to_string());
                    format!(
                        "OK {name} joined ({}/{})",
                        self.players.len(),
                        self.capacity
                    )
                }
            }
            (Some("LEAVE"), Some(name)) => {
                match self.players.iter().position(|p| p.as_str() == name) {
                    Some(index) => {
                        self.players.remove(index);
                        format!("OK {name} left ({}/{})", self.players.len(), self.capacity)
                    }
                    None => format!("ERR '{name}' is not in the room"),
                }
            }
            (Some("STATUS"), None) => {
                let who = if self.players.is_empty() {
                    String::from("(empty)")
                } else {
                    self.players.join(", ")
                };
                format!("OK {}/{} players: {who}", self.players.len(), self.capacity)
            }
            _ => String::from("ERR unknown or malformed command"),
        }
    }
}

/// Reads commands from one client until it disconnects, replying to each.
fn handle_client(stream: TcpStream, room: &mut Room) -> std::io::Result<()> {
    let peer = stream.peer_addr()?;
    println!("[{peer}] connected");

    // One handle to read lines from, a cloned handle to write responses with.
    let mut writer = stream.try_clone()?;
    let reader = BufReader::new(stream);

    for line in reader.lines() {
        let line = line?;
        let response = room.handle_command(&line);
        println!("[{peer}] {line:?} -> {response}");

        // Send the response back using the Write trait.
        writer.write_all(response.as_bytes())?;
        writer.write_all(b"\n")?;
        writer.flush()?;
    }

    println!("[{peer}] disconnected");
    Ok(())
}

fn main() -> std::io::Result<()> {
    // Bind to a local IP address and port.
    let listener = TcpListener::bind(ADDR)?;
    println!("Game server listening on {ADDR} (room capacity {CAPACITY})");

    let mut room = Room::new(CAPACITY);

    // Handle one connection at a time. (Concurrent clients come later.)
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_client(stream, &mut room) {
                    eprintln!("client error: {e}");
                }
            }
            Err(e) => eprintln!("connection failed: {e}"),
        }
    }
    Ok(())
}
