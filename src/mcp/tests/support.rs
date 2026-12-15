//! Helpers that start a server over a temporary data root and call its tools.

use super::super::*;

/// A server over a temporary data root and the fixture config.
pub(super) fn server(fx: &crate::mod_engine::tests::Fixture) -> Server {
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    Server::new(paths, fx.config.clone())
}

/// Sends one JSON-RPC tool call to the server and returns its reply.
pub(super) fn call(server: &mut Server, name: &str, arguments: Value) -> Value {
    let message = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}});
    server.handle(&message).unwrap()["result"].clone()
}
