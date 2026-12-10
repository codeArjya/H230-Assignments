use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
 
const ADDR: &str = "127.0.0.1:8080";
 
fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
 
    let commands: Vec<String> = if args.is_empty() {
        [
            "JOIN alice",
            "JOIN bob",
            "JOIN alice", // duplicate name -> error
            "JOIN carol",
            "JOIN dave",
            "JOIN john", // room is full -> error
            "STATUS",
            "LEAVE bob",
            "LEAVE alex", // not in room -> error
            "STATUS",
            "DANCE", // unknown command -> error
        ]
        .iter()
        .map(|c| c.to_string())
        .collect()
    } else {
        vec![args.join(" ")]
    };
 
    let mut stream = TcpStream::connect(ADDR)?;
    println!("Connected to {ADDR}\n");
    let mut reader = BufReader::new(stream.try_clone()?);
 
    for command in commands {
        writeln!(stream, "{command}")?; // send via the Write trait
        stream.flush()?;
 
        let mut response = String::new();
        reader.read_line(&mut response)?;
        println!("> {command}");
        println!("< {}\n", response.trim_end());
    }
    Ok(())
}