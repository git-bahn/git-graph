//! `git-graph model` and `git-graph model <model>` should end their output with a newline,
//! so the shell prompt starts on its own line (mentioned in #157).

use std::path::Path;
use std::process::{Command, Output};

fn git_graph(dir: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_git-graph"))
        .args(args)
        .current_dir(dir)
        .env("HOME", home)
        .output()
        .expect("failed to run git-graph")
}

#[test]
fn model_subcommand_output_ends_with_newline() {
    let tmp = std::env::temp_dir().join(format!("git-graph-model-newline-{}", std::process::id()));
    let repo = tmp.join("repo");
    let home = tmp.join("home");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&repo)
        .status()
        .expect("failed to run git init");
    assert!(status.success());

    let set = git_graph(&repo, &home, &["model", "git-flow"]);
    assert!(set.status.success());
    assert!(
        set.stderr.ends_with(b"\n"),
        "stderr of `git-graph model git-flow` does not end with a newline: {:?}",
        String::from_utf8_lossy(&set.stderr)
    );

    let show = git_graph(&repo, &home, &["model"]);
    assert!(show.status.success());
    assert_eq!(String::from_utf8_lossy(&show.stdout).trim_end(), "git-flow");
    assert!(
        show.stdout.ends_with(b"\n"),
        "stdout of `git-graph model` does not end with a newline: {:?}",
        String::from_utf8_lossy(&show.stdout)
    );

    std::fs::remove_dir_all(&tmp).ok();
}
