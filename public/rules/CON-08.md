# CON-08 Know what's lost when a future is dropped

Level: Must

Dropping a future stops it at its last `.await`, with the work half done. `select!` drops the branches that lose, and `timeout` drops what it was waiting for. Some calls can be dropped and started again without loss, such as `recv` on a Tokio channel. Others can't: `read_exact` and `write_all` forget how far they got. Look for "Cancel safety" in the documentation, or create the future once and keep polling it.

Avoid:

```rust
use std::{io, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt};

async fn read_frame(mut input: impl AsyncRead + Unpin) -> io::Result<[u8; 4]> {
    let mut frame = [0; 4];
    loop {
        tokio::select! {
            done = input.read_exact(&mut frame) => return done.map(|_| frame),
            () = tokio::time::sleep(Duration::from_secs(1)) => println!("still waiting"),
        }
    }
}
```

- `input.read_exact(&mut frame)`: Starts again on every turn, so bytes already read are lost

Prefer:

```rust
use std::{io, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt};

async fn read_frame(mut input: impl AsyncRead + Unpin) -> io::Result<[u8; 4]> {
    let mut frame = [0; 4];
    {
        let mut read = std::pin::pin!(input.read_exact(&mut frame));
        loop {
            tokio::select! {
                done = &mut read => break done?,
                () = tokio::time::sleep(Duration::from_secs(1)) => println!("still waiting"),
            };
        }
    };
    Ok(frame)
}
```

- `pin!(input.read_exact(&mut frame))`: Created once, before the loop
- `&mut read`: Carries on with the same read, so nothing is lost

See also:
- CON-02 Don't hold a lock across `.await`
- CON-09 Put a time limit on every wait for the outside world

Sources:
- Tokio: [select!: cancellation safety](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety)
- Oxide RFD 400: [Dealing with cancel safety in async Rust](https://rfd.shared.oxide.computer/rfd/400)
