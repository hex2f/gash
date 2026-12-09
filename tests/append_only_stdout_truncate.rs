//! gash started with stdout opened append-only (see `append_only_stdout.rs`) writes at the
//! end of the file after another handle has truncated it.

mod support;

use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `$OUT` is the file stdout goes to.
const SCRIPT: &str = r#"
echo first
: > "$OUT"
echo second
"#;

const TIMEOUT: Duration = Duration::from_secs(30);

/// Removes the output file even when an assertion fails.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn append_only_stdout_appends_after_truncate() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let scratch = Scratch(std::env::temp_dir().join(format!("gash-append-truncate-{}-{nanos}.txt", std::process::id())));
    // FILE_APPEND_DATA without FILE_WRITE_DATA, like Node's 'a'.
    let out = OpenOptions::new().append(true).create(true).open(&scratch.0).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_gash"))
        .arg("-c")
        .arg(SCRIPT)
        .env("OUT", &scratch.0)
        .stdin(Stdio::null())
        .stdout(out)
        .spawn()
        .expect("run gash");
    let job = support::ProcessJob::attach(&child);
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("wait for gash") {
            break status;
        }
        if start.elapsed() >= TIMEOUT {
            support::kill_tree(&mut child, &job);
            panic!("gash did not exit within {TIMEOUT:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let bytes = fs::read(&scratch.0).unwrap();
    assert_eq!(String::from_utf8_lossy(&bytes), "second\n", "file bytes: {bytes:?}");
    assert_eq!(status.code(), Some(0));
}
