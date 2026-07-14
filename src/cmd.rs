use crate::engine::Database;
use crate::protocol::RespFrame;

pub fn execute(db: &Database, frame: RespFrame) -> RespFrame {
    let cmd = match parse_command(frame) {
        Ok(c) => c,
        Err(e) => return RespFrame::Error(e),
    };
    match cmd {
        Cmd::Ping => RespFrame::SimpleString("PONG".into()),

        Cmd::Set { key, value } => match db.set(key, value) {
            Ok(()) => RespFrame::SimpleString("OK".into()),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Get { key } => match db.get(&key) {
            Ok(Some(v)) => RespFrame::BulkString(Some(v)),
            Ok(None) => RespFrame::BulkString(None),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Del { keys } => {
            let n = db.del(&keys);
            RespFrame::Integer(n as i64)
        }

        Cmd::Exists { keys } => {
            let n = db.exists(&keys);
            RespFrame::Integer(n as i64)
        }

        Cmd::Keys => {
            let keys = db.keys();
            let frames: Vec<RespFrame> = keys
                .into_iter()
                .map(|k| RespFrame::BulkString(Some(k)))
                .collect();
            RespFrame::Array(frames)
        }

        Cmd::Incr { key } => match db.incr(&key) {
            Ok(n) => RespFrame::Integer(n),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Decr { key } => match db.decr(&key) {
            Ok(n) => RespFrame::Integer(n),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Lpush { key, values } => match db.lpush(&key, &values) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Rpush { key, values } => match db.rpush(&key, &values) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Lpop { key } => match db.lpop(&key) {
            Ok(Some(v)) => RespFrame::BulkString(Some(v)),
            Ok(None) => RespFrame::BulkString(None),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Rpop { key } => match db.rpop(&key) {
            Ok(Some(v)) => RespFrame::BulkString(Some(v)),
            Ok(None) => RespFrame::BulkString(None),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Lrange { key, start, stop } => match db.lrange(&key, start, stop) {
            Ok(items) => {
                let frames: Vec<RespFrame> = items
                    .into_iter()
                    .map(|s| RespFrame::BulkString(Some(s)))
                    .collect();
                RespFrame::Array(frames)
            }
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Llen { key } => match db.llen(&key) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Hset { key, field, value } => match db.hset(&key, &field, &value) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Hget { key, field } => match db.hget(&key, &field) {
            Ok(Some(v)) => RespFrame::BulkString(Some(v)),
            Ok(None) => RespFrame::BulkString(None),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Hdel { key, fields } => match db.hdel(&key, &fields) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Hgetall { key } => match db.hgetall(&key) {
            Ok(pairs) => {
                let frames: Vec<RespFrame> = pairs
                    .into_iter()
                    .flat_map(|(k, v)| {
                        vec![
                            RespFrame::BulkString(Some(k)),
                            RespFrame::BulkString(Some(v)),
                        ]
                    })
                    .collect();
                RespFrame::Array(frames)
            }
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Sadd { key, members } => match db.sadd(&key, &members) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Srem { key, members } => match db.srem(&key, &members) {
            Ok(n) => RespFrame::Integer(n as i64),
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Smembers { key } => match db.smembers(&key) {
            Ok(members) => {
                let frames: Vec<RespFrame> = members
                    .into_iter()
                    .map(|s| RespFrame::BulkString(Some(s)))
                    .collect();
                RespFrame::Array(frames)
            }
            Err(e) => RespFrame::Error(e.to_string()),
        },

        Cmd::Sismember { key, member } => match db.sismember(&key, &member) {
            Ok(true) => RespFrame::Integer(1),
            Ok(false) => RespFrame::Integer(0),
            Err(e) => RespFrame::Error(e.to_string()),
        },
    }
}

enum Cmd {
    Ping,
    Set { key: String, value: String },
    Get { key: String },
    Del { keys: Vec<String> },
    Exists { keys: Vec<String> },
    Keys,
    Incr { key: String },
    Decr { key: String },
    Lpush { key: String, values: Vec<String> },
    Rpush { key: String, values: Vec<String> },
    Lpop { key: String },
    Rpop { key: String },
    Lrange { key: String, start: i64, stop: i64 },
    Llen { key: String },
    Hset { key: String, field: String, value: String },
    Hget { key: String, field: String },
    Hdel { key: String, fields: Vec<String> },
    Hgetall { key: String },
    Sadd { key: String, members: Vec<String> },
    Srem { key: String, members: Vec<String> },
    Smembers { key: String },
    Sismember { key: String, member: String },
}

fn parse_command(frame: RespFrame) -> Result<Cmd, String> {
    let arr = match frame {
        RespFrame::Array(arr) => arr,
        _ => return Err("expected array".into()),
    };
    if arr.is_empty() {
        return Err("empty command".into());
    }
    let name = match &arr[0] {
        RespFrame::BulkString(Some(s)) => s.to_uppercase(),
        _ => return Err("command name must be bulk string".into()),
    };

    let get_string = |f: &RespFrame| -> Result<String, String> {
        match f {
            RespFrame::BulkString(Some(s)) => Ok(s.clone()),
            _ => Err("expected bulk string".into()),
        }
    };

    let get_strings = |arr: &[RespFrame]| -> Result<Vec<String>, String> {
        arr.iter().map(get_string).collect()
    };

    let get_int = |f: &RespFrame| -> Result<i64, String> {
        match f {
            RespFrame::BulkString(Some(s)) => s.parse().map_err(|_| "not an integer".into()),
            RespFrame::Integer(n) => Ok(*n),
            _ => Err("expected integer".into()),
        }
    };

    match name.as_str() {
        "PING" => Ok(Cmd::Ping),

        "SET" => {
            if arr.len() < 3 {
                return Err("SET requires key and value".into());
            }
            Ok(Cmd::Set {
                key: get_string(&arr[1])?,
                value: get_string(&arr[2])?,
            })
        }
        "GET" => {
            if arr.len() < 2 {
                return Err("GET requires key".into());
            }
            Ok(Cmd::Get {
                key: get_string(&arr[1])?,
            })
        }
        "DEL" => Ok(Cmd::Del {
            keys: get_strings(&arr[1..])?,
        }),
        "EXISTS" => Ok(Cmd::Exists {
            keys: get_strings(&arr[1..])?,
        }),
        "KEYS" => Ok(Cmd::Keys),

        "INCR" => {
            if arr.len() < 2 {
                return Err("INCR requires key".into());
            }
            Ok(Cmd::Incr {
                key: get_string(&arr[1])?,
            })
        }
        "DECR" => {
            if arr.len() < 2 {
                return Err("DECR requires key".into());
            }
            Ok(Cmd::Decr {
                key: get_string(&arr[1])?,
            })
        }

        "LPUSH" => {
            if arr.len() < 3 {
                return Err("LPUSH requires key and values".into());
            }
            Ok(Cmd::Lpush {
                key: get_string(&arr[1])?,
                values: get_strings(&arr[2..])?,
            })
        }
        "RPUSH" => {
            if arr.len() < 3 {
                return Err("RPUSH requires key and values".into());
            }
            Ok(Cmd::Rpush {
                key: get_string(&arr[1])?,
                values: get_strings(&arr[2..])?,
            })
        }
        "LPOP" => {
            if arr.len() < 2 {
                return Err("LPOP requires key".into());
            }
            Ok(Cmd::Lpop {
                key: get_string(&arr[1])?,
            })
        }
        "RPOP" => {
            if arr.len() < 2 {
                return Err("RPOP requires key".into());
            }
            Ok(Cmd::Rpop {
                key: get_string(&arr[1])?,
            })
        }
        "LRANGE" => {
            if arr.len() < 4 {
                return Err("LRANGE requires key, start, stop".into());
            }
            Ok(Cmd::Lrange {
                key: get_string(&arr[1])?,
                start: get_int(&arr[2])?,
                stop: get_int(&arr[3])?,
            })
        }
        "LLEN" => {
            if arr.len() < 2 {
                return Err("LLEN requires key".into());
            }
            Ok(Cmd::Llen {
                key: get_string(&arr[1])?,
            })
        }

        "HSET" => {
            if arr.len() < 4 {
                return Err("HSET requires key, field, value".into());
            }
            Ok(Cmd::Hset {
                key: get_string(&arr[1])?,
                field: get_string(&arr[2])?,
                value: get_string(&arr[3])?,
            })
        }
        "HGET" => {
            if arr.len() < 3 {
                return Err("HGET requires key and field".into());
            }
            Ok(Cmd::Hget {
                key: get_string(&arr[1])?,
                field: get_string(&arr[2])?,
            })
        }
        "HDEL" => {
            if arr.len() < 3 {
                return Err("HDEL requires key and fields".into());
            }
            Ok(Cmd::Hdel {
                key: get_string(&arr[1])?,
                fields: get_strings(&arr[2..])?,
            })
        }
        "HGETALL" => {
            if arr.len() < 2 {
                return Err("HGETALL requires key".into());
            }
            Ok(Cmd::Hgetall {
                key: get_string(&arr[1])?,
            })
        }

        "SADD" => {
            if arr.len() < 3 {
                return Err("SADD requires key and members".into());
            }
            Ok(Cmd::Sadd {
                key: get_string(&arr[1])?,
                members: get_strings(&arr[2..])?,
            })
        }
        "SREM" => {
            if arr.len() < 3 {
                return Err("SREM requires key and members".into());
            }
            Ok(Cmd::Srem {
                key: get_string(&arr[1])?,
                members: get_strings(&arr[2..])?,
            })
        }
        "SMEMBERS" => {
            if arr.len() < 2 {
                return Err("SMEMBERS requires key".into());
            }
            Ok(Cmd::Smembers {
                key: get_string(&arr[1])?,
            })
        }
        "SISMEMBER" => {
            if arr.len() < 3 {
                return Err("SISMEMBER requires key and member".into());
            }
            Ok(Cmd::Sismember {
                key: get_string(&arr[1])?,
                member: get_string(&arr[2])?,
            })
        }

        _ => Err(format!("unknown command: {}", name)),
    }
}
