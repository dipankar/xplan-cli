//! End-to-end CLI tests in mock mode (no network, no keyring).

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

/// Run `xplan` with an isolated HOME/config dir and no XPLAN_* leakage.
fn xplan(home: &tempfile::TempDir) -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("xplan");
    for (k, _) in std::env::vars() {
        if k.starts_with("XPLAN_") || k == "RUST_LOG" {
            cmd.env_remove(k);
        }
    }
    cmd.env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .env("APPDATA", home.path());
    cmd
}

#[test]
fn mock_client_list_json_is_clean_stdout() {
    let home = tempfile::tempdir().unwrap();
    let out = xplan(&home)
        .args(["--mock", "--format", "json", "client", "list"])
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).expect("stdout must be pure JSON");
    assert!(v.as_array().unwrap().iter().any(|c| c["id"] == "C001"));
}

#[test]
fn xplan_mock_env_enables_mock_mode() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .env("XPLAN_MOCK", "true")
        .args(["--format", "minimal", "client", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("C001"));
}

#[test]
fn default_format_comes_from_env_and_pretty_false_compacts() {
    let home = tempfile::tempdir().unwrap();
    let out = xplan(&home)
        .env("XPLAN_OUTPUT_DEFAULT_FORMAT", "json")
        .env("XPLAN_OUTPUT_PRETTY", "false")
        .args(["--mock", "client", "get", "C001"])
        .assert()
        .success()
        .get_output()
        .clone();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        text.trim().lines().count(),
        1,
        "expected compact JSON, got: {text}"
    );
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["id"], "C001");
}

#[test]
fn client_get_with_include_is_single_json_document() {
    let home = tempfile::tempdir().unwrap();
    let out = xplan(&home)
        .args([
            "--mock",
            "-f",
            "json",
            "client",
            "get",
            "C001",
            "--include",
            "portfolio,insurance",
        ])
        .assert()
        .success()
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["portfolios"].is_array());
    assert!(v["insurance"].is_array());
}

#[test]
fn not_found_exits_4_with_json_error_on_stderr() {
    let home = tempfile::tempdir().unwrap();
    let out = xplan(&home)
        .args(["--mock", "--format", "json", "client", "get", "NOPE"])
        .assert()
        .code(4)
        .stdout(predicate::str::is_empty())
        .get_output()
        .clone();
    let v: Value = serde_json::from_slice(&out.stderr).expect("stderr must be one JSON object");
    assert_eq!(v["error"]["code"], "not_found");
}

#[test]
fn invalid_value_is_usage_error_exit_2() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .args(["--mock", "client", "list", "--status", "bogus"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Invalid status"));
    // clap-level usage errors also exit 2
    xplan(&home).args(["client", "frobnicate"]).assert().code(2);
}

#[test]
fn bad_config_env_is_config_error_exit_3() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .env("XPLAN_API_TIMEOUT_SECONDS", "not-a-number")
        .args(["--mock", "client", "list"])
        .assert()
        .code(3);
}

#[test]
fn config_set_get_and_file_permissions() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .args(["config", "set", "api.use_uat", "true"])
        .assert()
        .success();
    xplan(&home)
        .args(["config", "get", "api.use_uat"])
        .assert()
        .success()
        .stdout("true\n");
    xplan(&home)
        .args(["config", "set", "output.default_format", "yaml"])
        .assert()
        .code(2);
    xplan(&home)
        .args(["config", "set", "no.such_key", "1"])
        .assert()
        .code(2);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = home.path().join(".config/xplan-cli/config.toml");
        if path.exists() {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }
}

#[test]
fn mock_enabled_in_config_is_honoured() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .args(["config", "set", "mock.enabled", "true"])
        .assert()
        .success();
    xplan(&home)
        .args(["--format", "minimal", "client", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("C001"));
}

#[test]
fn mcp_stdio_stdout_contains_only_json_rpc() {
    let home = tempfile::tempdir().unwrap();
    let input = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_client_details","arguments":{"client_id":"NOPE"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":4,"method":"no/such"}"#,
        "\n",
    );
    let out = xplan(&home)
        .env("RUST_LOG", "debug")
        .args(["--mock", "mcp", "serve", "--transport", "stdio"])
        .write_stdin(input)
        .assert()
        .success()
        .get_output()
        .clone();

    let stdout = String::from_utf8(out.stdout).unwrap();
    let msgs: Vec<Value> = stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|_| panic!("non-JSON line on stdout: {l}")))
        .collect();
    // One response per request; none for the notification.
    let ids: Vec<i64> = msgs.iter().map(|m| m["id"].as_i64().unwrap()).collect();
    assert_eq!(ids, vec![1, 2, 3, 4]);
    let tools = msgs[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8);
    assert_eq!(msgs[2]["result"]["isError"], true);
    assert_eq!(msgs[3]["error"]["code"], -32601);
}

#[test]
fn mcp_http_transport_reports_not_implemented() {
    let home = tempfile::tempdir().unwrap();
    xplan(&home)
        .args(["--mock", "mcp", "serve", "--transport", "http"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("not implemented"));
}
