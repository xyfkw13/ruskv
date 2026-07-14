use anyhow::Result;
use bytes::BytesMut;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::engine::Database;
use crate::protocol::{encode, parse, RespFrame};
use crate::cmd;

pub async fn run(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("Ruskv server listening on {}", addr);
    let db = Database::new();

    loop {
        let (mut stream, peer) = listener.accept().await?;
        let db = db.clone();
        tokio::spawn(async move {
            let mut buf = BytesMut::with_capacity(4096);
            let mut tmp = vec![0u8; 1024];

            loop {
                match stream.read(&mut tmp).await {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        loop {
                            match parse(&mut buf) {
                                Ok(Some(frame)) => {
                                    let resp = cmd::execute(&db, frame);
                                    let out = encode(&resp);
                                    if stream.write_all(out.as_bytes()).await.is_err() {
                                        return;
                                    }
                                }
                                Ok(None) => break,
                                Err(e) => {
                                    let err = RespFrame::Error(format!("{}", e));
                                    let _ = stream.write_all(encode(&err).as_bytes()).await;
                                    return;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            println!("connection closed: {}", peer);
        });
    }
}
