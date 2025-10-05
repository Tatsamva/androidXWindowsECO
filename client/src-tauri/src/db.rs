use rusqlite::{params, Connection, Result};
use std::sync::Mutex;
use once_cell::sync::Lazy;


pub static DB: Lazy<Mutex<Connection>> = Lazy::new(|| {
    let conn = Connection::open("device_auth.db").expect("DB initialization failed");

    conn.execute(
        "CREATE TABLE IF NOT EXISTS device_auth (
        id INTEGER PRIMARY KEY,
        secure_token TEXT NOT NULL UNIQUE,
        device_name TEXT NOT NULL,
        last_ip TEXT,
        paired_at TEXT DEFAULT CURRENT_TIMESTAMP,
        last_seen TEXT DEFAULT CURRENT_TIMESTAMP
    )",
        [],
    ).expect("Failed to create table");

    Mutex::new(conn)
});

pub fn insert_device(secure_token: &str, device_name: &str) -> Result<()> {
    let conn = DB.lock().unwrap();

    // Clear previous pair (only 1 device allowed)
    conn.execute("DELETE FROM device_auth", [])?;

    conn.execute(
        "INSERT INTO device_auth (secure_token, device_name) VALUES (?, ?)",
        params![secure_token, device_name],
    )?;

    Ok(())
}

pub fn is_device_paired() -> bool {
    let conn = DB.lock().unwrap();

    let mut stmt = conn.prepare("SELECT COUNT(*) FROM device_auth").unwrap();
    let count: i64 = stmt.query_row([], |row| row.get(0)).unwrap_or(0);

    count > 0
}

pub fn get_device_name() -> Option<String> {
    let conn = DB.lock().ok()?;

    let mut stmt = conn.prepare("SELECT device_name FROM device_auth LIMIT 1").ok()?;
    
    let mut rows = stmt.query([]).ok()?;
    
    if let Some(row) = rows.next().ok()? {
        let name: String = row.get(0).ok()?;
        Some(name)
    } else {
        None
    }
}


pub fn is_token_valid(token: &str) -> bool {
    let conn = DB.lock().unwrap();

    let mut stmt = conn
        .prepare("SELECT COUNT(*) FROM device_auth WHERE secure_token = ?1")
        .unwrap();

    let count: i64 = stmt.query_row([token], |row| row.get(0)).unwrap_or(0);
    count > 0
}



pub fn clear_device() -> Result<()> {
    let conn = DB.lock().unwrap();
    conn.execute("DELETE FROM device_auth", [])?;
    Ok(())
}

pub fn update_ip(token: &str, ip: &str) {
    let conn = DB.lock().unwrap();

    let result = conn.execute(
        "UPDATE device_auth SET last_ip = ?1, last_seen = CURRENT_TIMESTAMP WHERE secure_token = ?2",
        [ip, token],
    );

    if let Err(err) = result {
        eprintln!("Failed to update IP for token {}: {}", token, err);
    }
}

pub fn drop_table() -> Result<()> {
    let conn = DB.lock().unwrap();
    conn.execute("DROP TABLE IF EXISTS device_auth", [])?;
    Ok(())
}

pub fn get_device_ip() -> Option<String> {
    let conn = DB.lock().ok()?;

    let mut stmt = conn.prepare("SELECT last_ip FROM device_auth LIMIT 1").ok()?;
    
    let mut rows = stmt.query([]).ok()?;
    
    if let Some(row) = rows.next().ok()? {
        let name: String = row.get(0).ok()?;
        Some(name)
    } else {
        None
    }
}
