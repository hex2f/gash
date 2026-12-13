//! `kill` and `kill -0` with a pid that is not a multiple of 4 reach no process. OpenProcess
//! ignores the low two bits of a pid, and `$BASHPID` of a subshell is such a pid.

use std::process::{Child, Command, Stdio};

/// `$P` is the pid of a running process.
const SCRIPT: &str = r#"
for d in 1 2 3; do
  kill -0 $((P + d)) 2>/dev/null; echo $?
  kill $((P + d)) 2>/dev/null; echo $?
done
"#;

/// Kills and reaps the target even when an assertion fails.
struct Target(Child);

impl Drop for Target {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn kill_skips_pids_with_low_bits_set() {
    // `read` waits on the open pipe until the guard kills the process.
    let mut target = Target(
        Command::new(env!("CARGO_BIN_EXE_gash"))
            .args(["-c", "read x"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start target"),
    );
    let pid = target.0.id();
    let out = Command::new(env!("CARGO_BIN_EXE_gash"))
        .arg("-c")
        .arg(SCRIPT)
        .env("P", pid.to_string())
        .stdin(Stdio::null())
        .output()
        .expect("run gash");
    let statuses: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(str::to_owned).collect();
    assert_eq!(statuses, vec!["1"; 6], "statuses of kill -0 and kill for pid {pid} plus 1, 2, 3");
    assert!(matches!(target.0.try_wait(), Ok(None)), "pid {pid} is no longer running");
}
