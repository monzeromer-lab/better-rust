//! Compiles and runs every Rust example in `content/` through `cargo test`.

macro_rules! chapters {
    ($($name:ident = $file:literal;)*) => {$(
        #[doc = include_str!(concat!("../../../content/chapters/", $file))]
        mod $name {}
    )*};
}

chapters! {
    errors = "01-errors.md";
    unsafe_code = "02-unsafe.md";
    numbers = "03-numbers.md";
    types = "04-types.md";
    ownership = "05-ownership.md";
    concurrency = "06-concurrency.md";
    security = "07-security.md";
    ffi = "08-ffi.md";
    dependencies = "09-dependencies.md";
    tooling = "10-tooling.md";
    testing = "11-testing.md";
    docs_naming = "12-docs-naming.md";
    performance = "13-performance.md";
    agents = "14-agents.md";
}
