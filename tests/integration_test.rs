use bytes::BytesMut;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use kvstore::protocol::{encode, parse, RespFrame};

async fn send_cmd(stream: &mut TcpStream, args: &[&str]) -> RespFrame {
    let frames: Vec<RespFrame> = args
        .iter()
        .map(|s| RespFrame::BulkString(Some(s.to_string())))
        .collect();
    let req = encode(&RespFrame::Array(frames));
    stream.write_all(req.as_bytes()).await.unwrap();

    let mut buf = BytesMut::with_capacity(4096);
    let mut tmp = vec![0u8; 1024];
    loop {
        let n = stream.read(&mut tmp).await.unwrap();
        buf.extend_from_slice(&tmp[..n]);
        if let Ok(Some(frame)) = parse(&mut buf) {
            return frame;
        }
    }
}

async fn connect() -> TcpStream {
    TcpStream::connect("127.0.0.1:6380").await.unwrap()
}

#[tokio::test]
async fn test_string_commands() {
    let mut s = connect().await;

    let resp = send_cmd(&mut s, &["SET", "name", "rust"]).await;
    assert_eq!(resp, RespFrame::SimpleString("OK".into()));

    let resp = send_cmd(&mut s, &["GET", "name"]).await;
    assert_eq!(resp, RespFrame::BulkString(Some("rust".into())));

    let resp = send_cmd(&mut s, &["GET", "nope"]).await;
    assert_eq!(resp, RespFrame::BulkString(None));

    let resp = send_cmd(&mut s, &["EXISTS", "name", "nope"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let resp = send_cmd(&mut s, &["DEL", "name"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let resp = send_cmd(&mut s, &["GET", "name"]).await;
    assert_eq!(resp, RespFrame::BulkString(None));
}

#[tokio::test]
async fn test_incr_decr() {
    let mut s = connect().await;

    let resp = send_cmd(&mut s, &["INCR", "cnt"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let resp = send_cmd(&mut s, &["INCR", "cnt"]).await;
    assert_eq!(resp, RespFrame::Integer(2));

    let resp = send_cmd(&mut s, &["DECR", "cnt"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let _ = send_cmd(&mut s, &["DEL", "cnt"]).await;
}

#[tokio::test]
async fn test_list_commands() {
    let mut s = connect().await;
    let _ = send_cmd(&mut s, &["DEL", "lst"]).await;

    let resp = send_cmd(&mut s, &["LPUSH", "lst", "a", "b", "c"]).await;
    assert_eq!(resp, RespFrame::Integer(3));

    let resp = send_cmd(&mut s, &["LRANGE", "lst", "0", "-1"]).await;
    assert!(matches!(resp, RespFrame::Array(_)));

    let resp = send_cmd(&mut s, &["LPOP", "lst"]).await;
    assert_eq!(resp, RespFrame::BulkString(Some("c".into())));

    let resp = send_cmd(&mut s, &["LLEN", "lst"]).await;
    assert_eq!(resp, RespFrame::Integer(2));

    let _ = send_cmd(&mut s, &["DEL", "lst"]).await;
}

#[tokio::test]
async fn test_hash_commands() {
    let mut s = connect().await;
    let _ = send_cmd(&mut s, &["DEL", "h"]).await;

    let resp = send_cmd(&mut s, &["HSET", "h", "f1", "v1"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let resp = send_cmd(&mut s, &["HGET", "h", "f1"]).await;
    assert_eq!(resp, RespFrame::BulkString(Some("v1".into())));

    let _ = send_cmd(&mut s, &["DEL", "h"]).await;
}

#[tokio::test]
async fn test_set_commands() {
    let mut s = connect().await;
    let _ = send_cmd(&mut s, &["DEL", "s"]).await;

    let resp = send_cmd(&mut s, &["SADD", "s", "x", "y"]).await;
    assert_eq!(resp, RespFrame::Integer(2));

    let resp = send_cmd(&mut s, &["SISMEMBER", "s", "x"]).await;
    assert_eq!(resp, RespFrame::Integer(1));

    let resp = send_cmd(&mut s, &["SISMEMBER", "s", "z"]).await;
    assert_eq!(resp, RespFrame::Integer(0));

    let _ = send_cmd(&mut s, &["DEL", "s"]).await;
}

#[tokio::test]
async fn test_ping() {
    let mut s = connect().await;
    let resp = send_cmd(&mut s, &["PING"]).await;
    assert_eq!(resp, RespFrame::SimpleString("PONG".into()));
}
