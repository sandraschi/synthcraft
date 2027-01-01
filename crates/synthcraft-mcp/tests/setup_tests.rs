//! `mcp setup` on the client files of a throwaway home: what it must not break or hide.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::{Command, Output};

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("synthcraft-setup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("in")).expect("dir");
        std::fs::create_dir_all(dir.join("out")).expect("dir");
        Self(craft_biz::confine::plain(dir.canonicalize().expect("dir")))
    }

    fn setup(&self, client: &str, more: &[&str]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_synthcraft-mcp"));
        for var in [
            "USERPROFILE",
            "HOME",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
        ] {
            cmd.env(var, &self.0);
        }
        cmd.env_remove("CODEX_HOME")
            .current_dir(&self.0)
            .args(["mcp", "setup", "--client", client])
            .args(more)
            .output()
            .expect("run")
    }

    /// `mcp setup` with the two folders the server needs, named relative to where it runs.
    fn setup_with_roots(&self, client: &str, more: &[&str]) -> Output {
        let roots = [
            "--automation-read-root",
            "in",
            "--automation-write-root",
            "out",
        ];
        self.setup(client, &[&roots[..], more].concat())
    }

    fn write(&self, file: &str, text: &str) -> PathBuf {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(&path, text).expect("write");
        path
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_left_entry_is_an_error_that_says_what_force_overwrites() {
    let home = Home::new("left");
    let raw = r#"{"mcpServers":{"synthcraft":{"command":"x","args":[],"env":{"KEY":"v"}}}}"#;
    let path = home.write(".cursor/mcp.json", raw);
    let out = home.setup_with_roots("cursor", &[]);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    for part in ["cursor", "--force", "folder lock", "own additions"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert_eq!(std::fs::read_to_string(path).expect("read"), raw);
}

#[test]
fn removing_what_is_not_there_succeeds_in_a_file_with_comments() {
    let home = Home::new("comments");
    let raw = "{\n  // mine\n  \"servers\": {}\n}\n";
    let path = home.write("Code/User/mcp.json", raw);
    let out = home.setup("vscode", &["--remove"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(std::fs::read_to_string(path).expect("read"), raw);
}

#[test]
fn a_quoted_codex_entry_gets_the_folders_and_no_second_definition() {
    let home = Home::new("codex");
    let path = home.write(
        ".codex/config.toml",
        "# mine\n[mcp_servers.\"synthcraft\"]\ncommand = \"old\"\n",
    );
    let out = home.setup_with_roots("codex", &["--force"]);
    assert!(out.status.success(), "{out:?}");
    let text = std::fs::read_to_string(path).expect("read");
    assert_eq!(text.matches("[mcp_servers.").count(), 1, "{text}");
    assert!(
        text.contains("--automation-read-root") && text.contains("# mine"),
        "{text}"
    );
}

#[test]
fn setup_without_usable_folders_is_an_error() {
    let home = Home::new("noroots");
    let path = home.write(".cursor/mcp.json", "{}");
    // The server would refuse to start in the client.
    assert!(!home.setup("cursor", &[]).status.success());
    let one = ["--automation-read-root", "in"];
    assert!(!home.setup("cursor", &one).status.success());
    let missing = [&one[..], &["--automation-write-root", "missing"]].concat();
    assert!(!home.setup("cursor", &missing).status.success());
    assert_eq!(std::fs::read_to_string(path).expect("read"), "{}");
}

#[test]
fn the_registered_server_starts_with_the_options_setup_was_given() {
    let home = Home::new("options");
    let path = home.write(".cursor/mcp.json", "{}");
    let options = [
        "--compact",
        "--structured",
        "--param-check",
        "strict",
        "--db",
        "synth.db",
    ];
    let out = home.setup_with_roots("cursor", &options);
    assert!(out.status.success(), "{out:?}");
    let config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    let args: Vec<String> =
        serde_json::from_value(config["mcpServers"]["synthcraft"]["args"].clone()).expect("args");
    for flag in ["--mcp", "--compact", "--structured", "strict"] {
        assert!(args.iter().any(|a| a == flag), "{flag}: {args:?}");
    }
    // A client starts the server in a folder of its own.
    for (flag, name) in [
        ("--automation-read-root", "in"),
        ("--automation-write-root", "out"),
        ("--db", "synth.db"),
    ] {
        let at = args.iter().position(|a| a == flag).expect(flag);
        assert_eq!(PathBuf::from(&args[at + 1]), home.0.join(name), "{args:?}");
    }
    let elsewhere = home.0.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("dir");
    let started = Command::new(env!("CARGO_BIN_EXE_synthcraft-mcp"))
        .args(&args)
        .current_dir(&elsewhere)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run");
    assert!(started.status.success(), "{started:?}");
    assert!(home.0.join("synth.db").is_file());

    // The same options find the entry again, also when a folder is gone by then.
    std::fs::remove_dir_all(home.0.join("in")).expect("remove");
    let out = home.setup_with_roots("cursor", &[&options[..], &["--remove"]].concat());
    assert!(out.status.success(), "{out:?}");
    assert!(!std::fs::read_to_string(&path)
        .expect("read")
        .contains("synthcraft"));
}

#[test]
fn an_entry_of_an_older_version_without_folders_can_be_removed() {
    let home = Home::new("older");
    let exe = craft_biz::confine::plain(PathBuf::from(env!("CARGO_BIN_EXE_synthcraft-mcp")));
    let raw = serde_json::json!({"mcpServers": {"synthcraft": {
        "command": exe, "args": ["--mcp", "--compact"]
    }}});
    let path = home.write(".cursor/mcp.json", &raw.to_string());
    let out = home.setup("cursor", &["--compact", "--remove"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!std::fs::read_to_string(path)
        .expect("read")
        .contains("synthcraft"));
}

#[test]
fn a_database_in_memory_stays_one_and_http_options_are_refused() {
    let home = Home::new("memory");
    let path = home.write(".cursor/mcp.json", "{}");
    for flag in ["--http-token-file", "--http-info-file"] {
        let out = home.setup_with_roots("cursor", &[flag, "x"]);
        assert!(!out.status.success(), "{flag}");
    }
    let out = home.setup_with_roots("cursor", &["--db", ":memory:"]);
    assert!(out.status.success(), "{out:?}");
    let text = std::fs::read_to_string(path).expect("read");
    assert!(text.contains("\":memory:\""), "{text}");
}
