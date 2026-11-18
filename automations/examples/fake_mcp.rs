//! The fake MCP server the tests use (tests/support/fake_mcp.rs), built as
//! a program. `cargo test` builds examples, so tests/mcp.rs finds it at
//! target/<profile>/examples/fake_mcp. Not part of the library.

#[path = "../tests/support/fake_mcp.rs"]
mod fake_mcp;

fn main() {
    fake_mcp::main()
}
