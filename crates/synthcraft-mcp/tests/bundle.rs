//! The Claude Desktop bundle must start with exactly the arguments its manifest gives.
//! Up to 0.8.0 the manifest passed no folders, so the server refused to start.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn bundle_manifest_starts_the_server() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mcpb/manifest.json");
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(manifest_path)?)?;

    let dir = std::env::temp_dir().join(format!("synthcraft bundle {}", std::process::id()));
    std::fs::create_dir_all(&dir)?;

    // Fill in the folders the way Claude Desktop does after asking for them.
    let settings = manifest["user_config"]
        .as_object()
        .ok_or("manifest has no user_config")?;
    let mut args = Vec::new();
    for arg in manifest["server"]["mcp_config"]["args"]
        .as_array()
        .ok_or("manifest has no args")?
    {
        let mut arg = arg.as_str().ok_or("argument is not text")?.to_string();
        for (key, setting) in settings {
            assert_eq!(setting["required"], true, "{key} must be required");
            arg = arg.replace(
                &format!("${{user_config.{key}}}"),
                &dir.display().to_string(),
            );
        }
        assert!(!arg.contains("${"), "unknown placeholder in {arg}");
        args.push(arg);
    }

    let mut child = Command::new(env!("CARGO_BIN_EXE_synthcraft-mcp"))
        .args(&args)
        .env("LOCALAPPDATA", &dir)
        .env("HOME", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    // A server that refuses to start closes the pipe; the assertion below reports why.
    let _ = writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"test","version":"1"}}}}}}"#
    );
    let _ = writeln!(stdin, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#);
    drop(stdin);

    let out = child.wait_with_output()?;
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("\"serverInfo\"") && stdout.contains("\"synth_status\""),
        "server did not start with {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
