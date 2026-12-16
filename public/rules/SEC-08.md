# SEC-08 Bind values in SQL, never format them in

Level: Must

A value pasted into a query becomes part of the query. Give the database the SQL and the values separately, and it treats the values as data whatever they contain. Don't try to clean the input instead: CISA and the FBI call that brittle and often possible to bypass. Every common Rust database crate can bind values.

Avoid:

```rust
use rusqlite::{Connection, Result};

fn count(db: &Connection, name: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM users WHERE name = '{name}'");
    db.query_row(&sql, [], |row| row.get(0))
}
```

- `'{name}'`: Given x' OR '1'='1, this counts every user

Prefer:

```rust
use rusqlite::{Connection, Result};

fn count(db: &Connection, name: &str) -> Result<i64> {
    let sql = "SELECT COUNT(*) FROM users WHERE name = ?1";
    db.query_row(sql, [name], |row| row.get(0))
}
```

- `?1`: A place for the value, which the query can't be changed through
- `[name]`: Sent beside the SQL, not inside it

Note: Table and column names can't be bound. If a user picks one, look it up in a fixed list.

See also:
- SEC-03 Never build a shell command from input

Sources:
- CISA and the FBI: [Eliminating SQL injection vulnerabilities in software](https://www.cisa.gov/resources-tools/resources/secure-design-alert-eliminating-sql-injection-vulnerabilities-software)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)
