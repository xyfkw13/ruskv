use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone)]
pub enum Value {
    String(String),
    List(Vec<String>),
    Hash(HashMap<String, String>),
    Set(HashSet<String>),
}

#[derive(Debug)]
pub enum EngineError {
    WrongType,
    KeyNotFound,
    IndexOutOfBounds,
    ParseIntError,
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            EngineError::WrongType => write!(
                f,
                "WRONGTYPE Operation against a key holding the wrong kind of value"
            ),
            EngineError::KeyNotFound => write!(f, "key not found"),
            EngineError::IndexOutOfBounds => write!(f, "index out of bounds"),
            EngineError::ParseIntError => write!(f, "value is not an integer"),
        }
    }
}

#[derive(Clone)]
pub struct Database {
    data: Arc<RwLock<HashMap<String, Value>>>,
}

impl Database {
    pub fn new() -> Self {
        Database {
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // ── String operations ──

    pub fn set(&self, key: String, value: String) -> Result<(), EngineError> {
        let mut db = self.data.write().unwrap();
        db.insert(key, Value::String(value));
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::String(v)) => Ok(Some(v.clone())),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(None),
        }
    }

    pub fn del(&self, keys: &[String]) -> usize {
        let mut db = self.data.write().unwrap();
        let mut count = 0;
        for key in keys {
            if db.remove(key).is_some() {
                count += 1;
            }
        }
        count
    }

    pub fn exists(&self, keys: &[String]) -> usize {
        let db = self.data.read().unwrap();
        keys.iter().filter(|k| db.contains_key(*k)).count()
    }

    pub fn keys(&self) -> Vec<String> {
        let db = self.data.read().unwrap();
        db.keys().cloned().collect()
    }

    pub fn incr(&self, key: &str) -> Result<i64, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get(key) {
            Some(Value::String(v)) => {
                let n: i64 = v.parse().map_err(|_| EngineError::ParseIntError)?;
                let new = n + 1;
                db.insert(key.to_string(), Value::String(new.to_string()));
                Ok(new)
            }
            None => {
                db.insert(key.to_string(), Value::String("1".to_string()));
                Ok(1)
            }
            Some(_) => Err(EngineError::WrongType),
        }
    }

    pub fn decr(&self, key: &str) -> Result<i64, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get(key) {
            Some(Value::String(v)) => {
                let n: i64 = v.parse().map_err(|_| EngineError::ParseIntError)?;
                let new = n - 1;
                db.insert(key.to_string(), Value::String(new.to_string()));
                Ok(new)
            }
            None => {
                db.insert(key.to_string(), Value::String("-1".to_string()));
                Ok(-1)
            }
            Some(_) => Err(EngineError::WrongType),
        }
    }

    // ── List operations ──

    pub fn lpush(&self, key: &str, values: &[String]) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        let list = match db.get_mut(key) {
            Some(Value::List(v)) => v,
            Some(_) => return Err(EngineError::WrongType),
            None => {
                db.insert(key.to_string(), Value::List(Vec::new()));
                match db.get_mut(key).unwrap() {
                    Value::List(v) => v,
                    _ => unreachable!(),
                }
            }
        };
        for val in values {
            list.insert(0, val.clone());
        }
        Ok(list.len())
    }

    pub fn rpush(&self, key: &str, values: &[String]) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        let list = match db.get_mut(key) {
            Some(Value::List(v)) => v,
            Some(_) => return Err(EngineError::WrongType),
            None => {
                db.insert(key.to_string(), Value::List(Vec::new()));
                match db.get_mut(key).unwrap() {
                    Value::List(v) => v,
                    _ => unreachable!(),
                }
            }
        };
        list.extend(values.iter().cloned());
        Ok(list.len())
    }

    pub fn lpop(&self, key: &str) -> Result<Option<String>, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get_mut(key) {
            Some(Value::List(v)) => Ok(if v.is_empty() { None } else { Some(v.remove(0)) }),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(None),
        }
    }

    pub fn rpop(&self, key: &str) -> Result<Option<String>, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get_mut(key) {
            Some(Value::List(v)) => Ok(v.pop()),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(None),
        }
    }

    pub fn lrange(&self, key: &str, start: i64, stop: i64) -> Result<Vec<String>, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::List(v)) => {
                let len = v.len() as i64;
                if len == 0 {
                    return Ok(Vec::new());
                }
                let s = if start < 0 { (len + start).max(0) } else { start } as usize;
                let mut e = if stop < 0 { (len + stop).max(0) } else { stop } as usize;
                if s >= v.len() || s > e {
                    return Ok(Vec::new());
                }
                if e >= v.len() {
                    e = v.len() - 1;
                }
                Ok(v[s..=e].to_vec())
            }
            Some(_) => Err(EngineError::WrongType),
            None => Ok(Vec::new()),
        }
    }

    pub fn llen(&self, key: &str) -> Result<usize, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::List(v)) => Ok(v.len()),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(0),
        }
    }

    // ── Hash operations ──

    pub fn hset(&self, key: &str, field: &str, value: &str) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        let hash = match db.get_mut(key) {
            Some(Value::Hash(h)) => h,
            Some(_) => return Err(EngineError::WrongType),
            None => {
                db.insert(key.to_string(), Value::Hash(HashMap::new()));
                match db.get_mut(key).unwrap() {
                    Value::Hash(h) => h,
                    _ => unreachable!(),
                }
            }
        };
        let is_new = !hash.contains_key(field);
        hash.insert(field.to_string(), value.to_string());
        Ok(if is_new { 1 } else { 0 })
    }

    pub fn hget(&self, key: &str, field: &str) -> Result<Option<String>, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::Hash(h)) => Ok(h.get(field).cloned()),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(None),
        }
    }

    pub fn hdel(&self, key: &str, fields: &[String]) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get_mut(key) {
            Some(Value::Hash(h)) => {
                let mut count = 0;
                for f in fields {
                    if h.remove(f).is_some() {
                        count += 1;
                    }
                }
                Ok(count)
            }
            Some(_) => Err(EngineError::WrongType),
            None => Ok(0),
        }
    }

    pub fn hgetall(&self, key: &str) -> Result<Vec<(String, String)>, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::Hash(h)) => {
                let mut pairs: Vec<_> = h.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                pairs.sort_by(|a, b| a.0.cmp(&b.0));
                Ok(pairs)
            }
            Some(_) => Err(EngineError::WrongType),
            None => Ok(Vec::new()),
        }
    }

    // ── Set operations ──

    pub fn sadd(&self, key: &str, members: &[String]) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        let set = match db.get_mut(key) {
            Some(Value::Set(s)) => s,
            Some(_) => return Err(EngineError::WrongType),
            None => {
                db.insert(key.to_string(), Value::Set(HashSet::new()));
                match db.get_mut(key).unwrap() {
                    Value::Set(s) => s,
                    _ => unreachable!(),
                }
            }
        };
        let before = set.len();
        for m in members {
            set.insert(m.clone());
        }
        Ok(set.len() - before)
    }

    pub fn srem(&self, key: &str, members: &[String]) -> Result<usize, EngineError> {
        let mut db = self.data.write().unwrap();
        match db.get_mut(key) {
            Some(Value::Set(s)) => {
                let mut count = 0;
                for m in members {
                    if s.remove(m) {
                        count += 1;
                    }
                }
                Ok(count)
            }
            Some(_) => Err(EngineError::WrongType),
            None => Ok(0),
        }
    }

    pub fn smembers(&self, key: &str) -> Result<Vec<String>, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::Set(s)) => {
                let mut members: Vec<_> = s.iter().cloned().collect();
                members.sort();
                Ok(members)
            }
            Some(_) => Err(EngineError::WrongType),
            None => Ok(Vec::new()),
        }
    }

    pub fn sismember(&self, key: &str, member: &str) -> Result<bool, EngineError> {
        let db = self.data.read().unwrap();
        match db.get(key) {
            Some(Value::Set(s)) => Ok(s.contains(member)),
            Some(_) => Err(EngineError::WrongType),
            None => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_get() {
        let db = Database::new();
        db.set("k1".into(), "v1".into()).unwrap();
        assert_eq!(db.get("k1").unwrap(), Some("v1".into()));
        assert_eq!(db.get("no").unwrap(), None);
    }

    #[test]
    fn test_del_exists() {
        let db = Database::new();
        db.set("a".into(), "1".into()).unwrap();
        db.set("b".into(), "2".into()).unwrap();
        assert_eq!(db.exists(&["a".into(), "c".into()]), 1);
        assert_eq!(db.del(&["a".into(), "b".into()]), 2);
        assert_eq!(db.exists(&["a".into()]), 0);
    }

    #[test]
    fn test_keys() {
        let db = Database::new();
        db.set("x".into(), "1".into()).unwrap();
        db.set("y".into(), "2".into()).unwrap();
        let mut ks = db.keys();
        ks.sort();
        assert_eq!(ks, vec!["x", "y"]);
    }

    #[test]
    fn test_incr_decr() {
        let db = Database::new();
        assert_eq!(db.incr("cnt").unwrap(), 1);
        assert_eq!(db.incr("cnt").unwrap(), 2);
        assert_eq!(db.decr("cnt").unwrap(), 1);
        assert_eq!(db.get("cnt").unwrap(), Some("1".into()));

        db.set("bad".into(), "abc".into()).unwrap();
        assert!(db.incr("bad").is_err());
    }

    #[test]
    fn test_concurrent_reads() {
        let db = Database::new();
        db.set("shared".into(), "val".into()).unwrap();
        let db = std::sync::Arc::new(db);
        let mut handles = vec![];
        for _ in 0..10 {
            let db = db.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..100 {
                    let v = db.get("shared").unwrap();
                    assert_eq!(v, Some("val".into()));
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
    }

    #[test]
    fn test_list_ops() {
        let db = Database::new();
        assert_eq!(db.lpush("mylist", &["b".into(), "a".into()]).unwrap(), 2);
        assert_eq!(db.rpush("mylist", &["c".into()]).unwrap(), 3);
        assert_eq!(
            db.lrange("mylist", 0, -1).unwrap(),
            vec!["a", "b", "c"]
        );
        assert_eq!(db.lpop("mylist").unwrap(), Some("a".into()));
        assert_eq!(db.rpop("mylist").unwrap(), Some("c".into()));
        assert_eq!(db.llen("mylist").unwrap(), 1);
        assert_eq!(db.lrange("mylist", 5, 10).unwrap(), Vec::<String>::new());
        assert_eq!(db.lrange("nope", 0, -1).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn test_hash_ops() {
        let db = Database::new();
        assert_eq!(db.hset("h", "f1", "v1").unwrap(), 1);
        assert_eq!(db.hset("h", "f1", "v2").unwrap(), 0);
        assert_eq!(db.hget("h", "f1").unwrap(), Some("v2".into()));
        assert_eq!(db.hdel("h", &["f1".into()]).unwrap(), 1);
        assert_eq!(db.hget("h", "f1").unwrap(), None);
        db.hset("h", "a", "1").unwrap();
        db.hset("h", "b", "2").unwrap();
        assert_eq!(
            db.hgetall("h").unwrap(),
            vec![("a".into(), "1".into()), ("b".into(), "2".into())]
        );
    }

    #[test]
    fn test_set_ops() {
        let db = Database::new();
        assert_eq!(db.sadd("s", &["a".into(), "b".into()]).unwrap(), 2);
        assert_eq!(db.sadd("s", &["a".into()]).unwrap(), 0);
        assert!(db.sismember("s", "a").unwrap());
        assert!(!db.sismember("s", "c").unwrap());
        assert_eq!(db.srem("s", &["a".into()]).unwrap(), 1);
        assert_eq!(db.smembers("s").unwrap(), vec!["b"]);
    }

    #[test]
    fn test_wrong_type_checks() {
        let db = Database::new();
        db.set("k".into(), "str".into()).unwrap();
        assert!(db.lpush("k", &["x".into()]).is_err());
        assert!(db.hset("k", "f", "v").is_err());
        assert!(db.sadd("k", &["m".into()]).is_err());
        assert!(db.lrange("k", 0, -1).is_err());
        assert!(db.hget("k", "f").is_err());
        assert!(db.smembers("k").is_err());
    }
}
