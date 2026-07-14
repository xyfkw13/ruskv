use anyhow::{bail, Result};
use bytes::{Buf, BytesMut};

#[derive(Debug, Clone, PartialEq)]
pub enum RespFrame {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<String>),
    Array(Vec<RespFrame>),
}

pub fn encode(frame: &RespFrame) -> String {
    match frame {
        RespFrame::SimpleString(s) => format!("+{}\r\n", s),
        RespFrame::Error(s) => format!("-{}\r\n", s),
        RespFrame::Integer(n) => format!(":{}\r\n", n),
        RespFrame::BulkString(Some(s)) => format!("${}\r\n{}\r\n", s.len(), s),
        RespFrame::BulkString(None) => "$-1\r\n".to_string(),
        RespFrame::Array(arr) => {
            let mut out = format!("*{}\r\n", arr.len());
            for f in arr {
                out.push_str(&encode(f));
            }
            out
        }
    }
}

pub fn parse(buf: &mut BytesMut) -> Result<Option<RespFrame>> {
    if buf.is_empty() {
        return Ok(None);
    }
    match buf[0] as char {
        '+' => parse_line_frame(buf, |s| RespFrame::SimpleString(s)),
        '-' => parse_line_frame(buf, |s| RespFrame::Error(s)),
        ':' => parse_line_frame(buf, |s| {
            RespFrame::Integer(s.parse().unwrap_or(0))
        }),
        '$' => parse_bulk_string(buf),
        '*' => parse_array(buf),
        _ => bail!("unknown RESP type byte: {}", buf[0] as char),
    }
}

fn parse_line_frame<F>(buf: &mut BytesMut, make: F) -> Result<Option<RespFrame>>
where
    F: Fn(String) -> RespFrame,
{
    let saved = buf.clone();
    buf.advance(1);
    match read_line(buf) {
        Some(line) => Ok(Some(make(line))),
        None => {
            *buf = saved;
            Ok(None)
        }
    }
}

fn read_line(buf: &mut BytesMut) -> Option<String> {
    let pos = buf.iter().position(|&b| b == b'\n')?;
    if pos == 0 || buf[pos - 1] != b'\r' {
        return None;
    }
    let line = String::from_utf8_lossy(&buf[..pos - 1]).to_string();
    buf.advance(pos + 1);
    Some(line)
}

fn parse_bulk_string(buf: &mut BytesMut) -> Result<Option<RespFrame>> {
    let saved = buf.clone();
    buf.advance(1);
    match read_line(buf) {
        Some(line) => {
            let len: i64 = match line.parse() {
                Ok(n) => n,
                Err(_) => {
                    *buf = saved;
                    bail!("invalid bulk string length: {}", line);
                }
            };
            if len == -1 {
                return Ok(Some(RespFrame::BulkString(None)));
            }
            let len = len as usize;
            if buf.len() < len + 2 {
                *buf = saved;
                return Ok(None);
            }
            let data = String::from_utf8_lossy(&buf[..len]).to_string();
            buf.advance(len + 2);
            Ok(Some(RespFrame::BulkString(Some(data))))
        }
        None => {
            *buf = saved;
            Ok(None)
        }
    }
}

fn parse_array(buf: &mut BytesMut) -> Result<Option<RespFrame>> {
    let saved = buf.clone();
    buf.advance(1);
    let line = match read_line(buf) {
        Some(l) => l,
        None => {
            *buf = saved;
            return Ok(None);
        }
    };
    let count: i64 = match line.parse() {
        Ok(n) => n,
        Err(_) => {
            *buf = saved;
            bail!("invalid array length: {}", line);
        }
    };
    if count == -1 {
        return Ok(Some(RespFrame::Array(Vec::new())));
    }
    let count = count as usize;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        match parse(buf)? {
            Some(frame) => items.push(frame),
            None => {
                *buf = saved;
                return Ok(None);
            }
        }
    }
    Ok(Some(RespFrame::Array(items)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_simple() {
        assert_eq!(encode(&RespFrame::SimpleString("OK".into())), "+OK\r\n");
        assert_eq!(encode(&RespFrame::Error("oops".into())), "-oops\r\n");
        assert_eq!(encode(&RespFrame::Integer(42)), ":42\r\n");
        assert_eq!(encode(&RespFrame::BulkString(None)), "$-1\r\n");
        assert_eq!(
            encode(&RespFrame::BulkString(Some("hi".into()))),
            "$2\r\nhi\r\n"
        );
    }

    #[test]
    fn test_encode_array() {
        let arr = RespFrame::Array(vec![
            RespFrame::BulkString(Some("SET".into())),
            RespFrame::BulkString(Some("k".into())),
            RespFrame::BulkString(Some("v".into())),
        ]);
        assert_eq!(
            encode(&arr),
            "*3\r\n$3\r\nSET\r\n$1\r\nk\r\n$1\r\nv\r\n"
        );
    }

    #[test]
    fn test_roundtrip() {
        let cases = vec![
            RespFrame::SimpleString("OK".into()),
            RespFrame::Error("oops".into()),
            RespFrame::Integer(-1),
            RespFrame::BulkString(None),
            RespFrame::BulkString(Some("hello".into())),
            RespFrame::Array(vec![
                RespFrame::BulkString(Some("GET".into())),
                RespFrame::BulkString(Some("key".into())),
            ]),
        ];
        for frame in cases {
            let encoded = encode(&frame);
            let mut buf = BytesMut::from(encoded.as_bytes());
            let decoded = parse(&mut buf).unwrap().unwrap();
            assert_eq!(frame, decoded);
        }
    }

    #[test]
    fn test_partial_read() {
        let mut buf = BytesMut::from(&b"$5\r\nhel"[..]);
        assert!(parse(&mut buf).unwrap().is_none());

        buf.extend_from_slice(b"lo\r\n");
        let frame = parse(&mut buf).unwrap().unwrap();
        assert_eq!(frame, RespFrame::BulkString(Some("hello".into())));
    }
}
