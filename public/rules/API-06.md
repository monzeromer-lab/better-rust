# API-06 Use a builder once optional settings pile up

Level: Consider
Checked by: `clippy::too_many_arguments`

For one or two options, constructors such as `new` and `with_timeout` are simpler. Beyond that, a builder reads better and can grow without breaking callers. Keep the setters infallible and validate everything in `build()`, where rules that span several fields can be checked.

Prefer:

```rust
#[derive(Debug)]
pub struct Pool {
    min: u32,
    max: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MinAboveMax {
    pub min: u32,
    pub max: u32,
}

#[derive(Debug, Default)]
pub struct PoolBuilder {
    min: u32,
    max: Option<u32>,
}

impl Pool {
    pub fn builder() -> PoolBuilder {
        PoolBuilder::default()
    }
}

impl PoolBuilder {
    pub fn min(mut self, min: u32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: u32) -> Self {
        self.max = Some(max);
        self
    }

    pub fn build(self) -> Result<Pool, MinAboveMax> {
        let max = self.max.unwrap_or(10);
        if self.min > max {
            return Err(MinAboveMax { min: self.min, max });
        }
        Ok(Pool { min: self.min, max })
    }
}
```

- `mut self, min: u32`: Takes and returns self, so calls chain
- `if self.min > max`: Settings are checked together, once, at the end
- `Result<Pool, MinAboveMax>`: An error of its own, which also needs Display and Error (ERR-05)

Sources:
- Microsoft M-INIT-BUILDER: [Complex type construction has builders](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-INIT-BUILDER)
- Microsoft M-BUILD-RESULT: [Builders validate in final `.build()`](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-BUILD-RESULT)
- Rust project C-BUILDER: [Builders enable construction of complex values](https://rust-lang.github.io/api-guidelines/type-safety.html#builders-enable-construction-of-complex-values-c-builder)
