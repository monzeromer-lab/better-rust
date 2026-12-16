# CON-09 Put a time limit on every wait for the outside world

Level: Should

A server that accepts your connection and then says nothing can hold a task, its memory and its connection forever. Enough of those and your service stops too. Choose the limit from how long the other side normally takes, and treat running out of time as an ordinary error. Before you retry, check that doing the work twice does no harm.

Avoid:

```rust
use tokio::net::TcpStream;

async fn connect(address: &str) -> io::Result<TcpStream> {
    TcpStream::connect(address).await
}
```

- `.await`: Could wait for minutes, and you didn't choose how long

Prefer:

```rust
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};

/// Nearly every connection is made within 200 ms.
const CONNECT_LIMIT: Duration = Duration::from_secs(2);

async fn connect(address: &str) -> io::Result<TcpStream> {
    timeout(CONNECT_LIMIT, TcpStream::connect(address)).await?
}
```

- `.await?`: Too slow becomes an `io::Error` of the kind `TimedOut`

Note: A timeout drops the future it was waiting for (see CON-08). It also can't interrupt blocking code, because it only gets a turn when the task yields.

See also:
- CON-08 Know what's lost when a future is dropped

Sources:
- Amazon Web Services: [Timeouts, retries, and backoff with jitter](https://builder.aws.com/content/3EumjoZascWd1oZiEgL8ORlv3qE/timeouts-retries-and-backoff-with-jitter)
- Tokio: [timeout](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)
