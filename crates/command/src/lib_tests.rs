use std::ffi::OsStr;
use std::path::Path;

use crate::blocking::Command;

#[test]
fn test_command_new_get_program() {
    let cmd = Command::new("echo");
    assert_eq!(cmd.get_program(), OsStr::new("echo"));
}

#[test]
fn test_command_arg_get_args() {
    let mut cmd = Command::new("echo");
    cmd.arg("first").arg("second");
    let args: Vec<&OsStr> = cmd.get_args().collect();
    assert_eq!(args, &[OsStr::new("first"), OsStr::new("second")]);
}

#[test]
fn test_command_args_get_args() {
    let mut cmd = Command::new("echo");
    cmd.args(["first", "second", "third"]);
    let args: Vec<&OsStr> = cmd.get_args().collect();
    assert_eq!(
        args,
        &[
            OsStr::new("first"),
            OsStr::new("second"),
            OsStr::new("third")
        ]
    );
}

#[test]
fn test_command_env_get_envs() {
    let mut cmd = Command::new("printenv");
    cmd.env("TERM", "dumb");
    cmd.env_remove("TZ");
    let envs: Vec<(&OsStr, Option<&OsStr>)> = cmd.get_envs().collect();
    assert_eq!(
        envs,
        &[
            (OsStr::new("TERM"), Some(OsStr::new("dumb"))),
            (OsStr::new("TZ"), None)
        ]
    );
}

#[test]
fn test_command_current_dir() {
    let mut cmd = Command::new("ls");
    assert_eq!(cmd.get_current_dir(), None);
    cmd.current_dir("/bin");
    assert_eq!(cmd.get_current_dir(), Some(Path::new("/bin")));
}

#[test]
fn test_command_stdout_sets_flag() {
    let mut cmd = Command::new("echo");
    cmd.stdout(std::process::Stdio::null());
    // Just verify it compiles and doesn't panic; the internal flag is private.
    let _ = cmd;
}

#[test]
fn test_command_stderr_sets_flag() {
    let mut cmd = Command::new("echo");
    cmd.stderr(std::process::Stdio::null());
    let _ = cmd;
}

#[test]
fn test_command_stdin_sets_flag() {
    let mut cmd = Command::new("echo");
    cmd.stdin(std::process::Stdio::null());
    let _ = cmd;
}

#[test]
fn test_command_chain_builder_methods() {
    let mut cmd = Command::new("sh");
    cmd.arg("-c");
    cmd.arg("echo hello");
    cmd.current_dir("/tmp");
    cmd.env("FOO", "bar");
    let args: Vec<&OsStr> = cmd.get_args().collect();
    assert_eq!(args, &[OsStr::new("-c"), OsStr::new("echo hello")]);
    assert_eq!(cmd.get_current_dir(), Some(Path::new("/tmp")));
    let envs: Vec<(&OsStr, Option<&OsStr>)> = cmd.get_envs().collect();
    assert_eq!(envs, &[(OsStr::new("FOO"), Some(OsStr::new("bar")))]);
}
