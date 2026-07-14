use anyhow::Result;
use bytes::BytesMut;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use kvstore::protocol::{encode, parse, RespFrame};

pub async fn run(addr: &str) -> Result<()> {
    let mut stream = TcpStream::connect(addr).await?;
    println!("Connected to {}. Type commands, /quit to exit.", addr);

    let stdin = tokio::io::BufReader::new(tokio::io::stdin());
    let mut reader = stdin;
    let mut line = String::new();

    loop {
        line.clear();
        reader.read_line(&mut line).await?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "/quit" || trimmed == "/exit" {
            break;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        let frames: Vec<RespFrame> = tokens
            .into_iter()
            .map(|t| RespFrame::BulkString(Some(t.to_string())))
            .collect();
        let req = RespFrame::Array(frames);
        let out = encode(&req);
        stream.write_all(out.as_bytes()).await?;

        let mut buf = BytesMut::with_capacity(4096);
        let mut tmp = vec![0u8; 1024];

        loop {
            let n = stream.read(&mut tmp).await?;
            if n == 0 {
                println!("Server closed connection");
                return Ok(());
            }
            buf.extend_from_slice(&tmp[..n]);
            match parse(&mut buf)? {
                Some(frame) => {
                    print_response(&frame);
                    break;
                }
                None => continue,
            }
        }
    }
    Ok(())
}

fn print_response(frame: &RespFrame) {
    match frame {
        RespFrame::SimpleString(s) => println!("{}", s),
        RespFrame::Error(s) => println!("(error) {}", s),
        RespFrame::Integer(n) => println!("(integer) {}", n),
        RespFrame::BulkString(Some(s)) => println!("\"{}\"", s),
        RespFrame::BulkString(None) => println!("(nil)"),
        RespFrame::Array(arr) => {
            if arr.is_empty() {
                println!("(empty array)");
            } else {
                for (i, item) in arr.iter().enumerate() {
                    print!("{}) ", i + 1);
                    print_response(item);
                }
            }
        }
    }
}
