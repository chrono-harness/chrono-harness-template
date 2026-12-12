use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};

extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}
const MODES: &[&str] = &[
    "installed",
    "action",
    "disabled",
    "disabled-short",
    "almost-disabled",
    "action-disabled",
    "disabled-empty-trusted",
    "disabled-no-trusted",
    "no-args",
    "empty-platform",
    "two-args",
    "extra",
    "empty-executable",
    "empty-recipe",
    "missing-executable",
    "shasum",
    "pin-no-lf",
    "pin-extra-lf",
    "digest-extra-lf",
    "digest-no-space",
    "digest-wrong",
    "raw-repo",
    "raw-pin",
    "retention",
    "fail-sh",
    "fail-mktemp",
    "fail-settings",
    "fail-which",
    "fail-config",
    "fail-install",
    "fail-cp",
    "fail-vars",
    "fail-sha256sum",
    "fail-shasum",
    "fail-cmp",
    "fail-jq",
    "fail-prepare",
    "fail-rm",
    "miss-mktemp",
    "miss-mise",
    "miss-jq",
    "miss-cmp",
    "miss-hashes",
    "miss-cp",
    "miss-rm",
    "miss-sh",
    "no-scratch",
    "signal-HUP",
    "signal-INT",
    "signal-TERM",
];
fn disabled(mode: &str) -> bool {
    mode.starts_with("disabled")
        || matches!(
            mode,
            "action-disabled" | "fail-cp" | "fail-install" | "miss-cp" | "fail-config"
        )
}
fn retention(mode: &str) -> bool {
    matches!(mode, "retention" | "fail-sh" | "miss-sh")
}
fn read_stdin() -> Vec<u8> {
    let mut data = Vec::new();
    io::stdin().read_to_end(&mut data).unwrap();
    data
}
fn stand_in(name: &str, mode: &str) {
    let args: Vec<String> = env::args().skip(1).collect();
    let stage = match name {
        "mise" => match args[0].as_str() {
            "-C" => "install",
            arg => arg,
        },
        "chrono-host-bootstrap" => "prepare",
        other => other,
    };
    let input = if matches!(stage, "cmp" | "sha256sum" | "shasum" | "prepare") {
        read_stdin()
    } else {
        vec![]
    };
    let content = match stage {
        "sha256sum" | "shasum" => {
            assert_eq!(input, fs::read(env::current_exe().unwrap()).unwrap());
            "bootstrap bytes".to_owned()
        }
        _ => format!("{input:?}"),
    };
    let mut trace = OpenOptions::new()
        .append(true)
        .create(true)
        .open("trace")
        .unwrap();
    writeln!(
        trace,
        "{stage} {args:?} {content} {:?} {:?}",
        env::var_os("MISE_TRUSTED_CONFIG_PATHS"),
        env::var_os("MISE_DISABLE_TOOLS")
    )
    .unwrap();
    if mode == format!("fail-{stage}") {
        eprintln!("failed {stage}");
        exit(43);
    }
    let mut out = io::stdout().lock();
    let root = env::current_dir().unwrap();
    let scratch = root.join("tmp stage");
    match stage {
        "mktemp" => {
            if mode != "no-scratch" {
                fs::create_dir(&scratch).unwrap();
            }
            writeln!(out, "{}", scratch.display()).unwrap();
        }
        "rm" => {
            assert_eq!(args[2], scratch.to_str().unwrap());
            if scratch.is_dir() {
                fs::remove_dir_all(scratch).unwrap();
            }
        }
        "settings" => {
            if mode == "disabled-short" {
                writeln!(out, "[\"chrono-host-bootstrap\"]").unwrap();
            } else if disabled(mode) {
                writeln!(out, "[\"extra\", \"http:chrono-host-bootstrap\"]").unwrap();
            } else if mode == "almost-disabled" {
                writeln!(out, "[\"http:chrono-host-bootstrap-dev\"]").unwrap();
            } else {
                writeln!(out, "[]").unwrap();
            }
        }
        "config" | "vars" => {
            let data: &[u8] = match mode {
                "pin-no-lf" => b"sha256:good",
                "pin-extra-lf" => b"sha256:good\n\n",
                "raw-pin" => b"sha256:\xfe\n",
                _ => b"sha256:good\n",
            };
            out.write_all(data).unwrap();
        }
        "which" => {
            writeln!(
                out,
                "{}\n",
                root.join("bin/chrono-host-bootstrap").display()
            )
            .unwrap();
        }
        "cp" => {
            fs::copy(&args[0], &args[1]).unwrap();
        }
        "install" => {
            let once = Path::new(&args[4]);
            fs::create_dir(once).unwrap();
            symlink(
                env::current_exe().unwrap(),
                once.join("chrono-host-bootstrap"),
            )
            .unwrap();
        }
        "sha256sum" | "shasum" => {
            let data: &[u8] = match mode {
                "digest-extra-lf" => b"good  -\n\n",
                "digest-no-space" => b"good\n",
                "digest-wrong" => b"bad  -\n",
                "raw-pin" => b"\xfe  -\n",
                _ => b"good  -\n",
            };
            out.write_all(data).unwrap();
        }
        "cmp" => {
            if fs::read(&args[2]).unwrap() != input {
                exit(1);
            }
        }
        "jq" => {
            if mode == "raw-repo" {
                out.write_all(b"r\xfe n\nline\n\n").unwrap();
            } else {
                out.write_all(b"org/repo\n").unwrap();
            }
        }
        "prepare" => {
            fs::write("prepared", &input).unwrap();
            writeln!(out, "prepared").unwrap();
            if let Some(signal) = mode.strip_prefix("signal-") {
                let signal = match signal {
                    "HUP" => 1,
                    "INT" => 2,
                    "TERM" => 15,
                    _ => unreachable!(),
                };
                let pid = fs::read_to_string("entry.pid").unwrap().parse().unwrap();
                assert_eq!(unsafe { kill(pid, signal) }, 0);
            }
        }
        "sh" => {
            fs::write("retained", b"kept").unwrap();
        }
        _ => unreachable!(),
    }
}
#[derive(Debug, PartialEq)]
struct Observation {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: String,
    trace: String,
    effects: Vec<(String, Vec<u8>)>,
}
fn main() {
    if let Ok(mode) = env::var("TEMPLATE_SETUP_CASE") {
        let invoked = env::args_os().next().unwrap();
        let name = Path::new(&invoked).file_name().unwrap().to_str().unwrap();
        // Bootstrap arguments may contain arbitrary non-UTF-8 bytes.
        if mode == "raw-repo" && name == "chrono-host-bootstrap" {
            use std::os::unix::ffi::OsStrExt;
            let args: Vec<_> = env::args_os().skip(1).collect();
            assert_eq!(args[2].as_os_str().as_bytes(), b"r\xfe n\nline");
            let mut trace = OpenOptions::new().append(true).open("trace").unwrap();
            writeln!(trace, "prepare {args:?}").unwrap();
            return;
        }
        stand_in(name, &mode);
        return;
    }
    let argv: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let original = fs::read(&argv[0]).unwrap();
    let replacement = fs::read(&argv[1]).unwrap();
    let binary = fs::canonicalize(&argv[2]).unwrap();
    fs::create_dir(&argv[3]).unwrap();
    let root = fs::canonicalize(&argv[3]).unwrap();
    let platform = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let dest = root
        .join(".chrono-harness/verification/host")
        .join(platform);
    fs::create_dir_all(&dest).unwrap();
    symlink(binary, dest.join("template-host")).unwrap();
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    let config = root.join(".config/mise/conf.d");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("chrono-harness.toml"), "source of pin\n").unwrap();
    let mut differences = 0;
    for mode in MODES.iter().copied() {
        for cmd in [
            "mktemp",
            "rm",
            "mise",
            "cp",
            "sha256sum",
            "shasum",
            "cmp",
            "jq",
            "chrono-host-bootstrap",
            "sh",
        ] {
            let path = bin.join(cmd);
            if path.is_symlink() {
                fs::remove_file(&path).unwrap();
            }
            let lacks = mode == format!("miss-{cmd}")
                || (cmd == "sha256sum" && matches!(mode, "shasum" | "fail-shasum" | "miss-hashes"))
                || (cmd == "shasum" && mode == "miss-hashes");
            if !lacks {
                symlink(env::current_exe().unwrap(), path).unwrap();
            }
        }
        let entry = ".chrono-harness/setup.sh";
        let retention_file = root.join(".chrono-harness/setup-check-retention.sh");
        if retention_file.is_file() {
            fs::remove_file(&retention_file).unwrap();
        }
        if retention(mode) {
            fs::write(&retention_file, b"retention").unwrap();
        }
        let argv: &[&str] = match mode {
            "no-args" => &[],
            "empty-platform" => &[""],
            "two-args" => &["platform", "unused"],
            "extra" => &[
                "platform",
                "bin/chrono-host-bootstrap",
                "recipe space",
                "extra",
            ],
            "empty-executable" => &["platform", "", "recipe space"],
            "empty-recipe" => &["platform", "bin/chrono-host-bootstrap", ""],
            "action" | "action-disabled" => {
                &["platform", "bin/chrono-host-bootstrap", "recipe space"]
            }
            "missing-executable" => &["platform", "absent", "recipe space"],
            _ => &["platform"],
        };
        let mut results = Vec::new();
        for source in [&original, &replacement] {
            for name in ["trace", "prepared", "retained"] {
                let path = root.join(name);
                if path.is_file() {
                    fs::remove_file(path).unwrap();
                }
            }
            let tmp = root.join("tmp stage");
            if tmp.is_dir() {
                fs::remove_dir_all(&tmp).unwrap();
            }
            fs::write(root.join(entry), source).unwrap();
            fs::write(root.join("trace"), []).unwrap();
            let mut sh = Command::new("/bin/sh");
            sh.current_dir(&root)
                .arg(entry)
                .args(argv)
                .env("TEMPLATE_SETUP_CASE", mode)
                .env("PATH", &bin)
                .env("MISE_DISABLE_TOOLS", "previous")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            match mode {
                "disabled-empty-trusted" => sh.env("MISE_TRUSTED_CONFIG_PATHS", ""),
                "disabled-no-trusted" => sh.env_remove("MISE_TRUSTED_CONFIG_PATHS"),
                _ => sh.env("MISE_TRUSTED_CONFIG_PATHS", "prior:item"),
            };
            let mut child = sh.spawn().unwrap();
            fs::write(root.join("entry.pid"), child.id().to_string()).unwrap();
            let _ = child.stdin.take().unwrap().write_all(b"input\x00\xfe\n");
            let out = child.wait_with_output().unwrap();
            let mut effects = Vec::new();
            for name in [
                "prepared",
                "retained",
                "tmp stage/pin",
                "tmp stage/mise.toml",
            ] {
                if let Ok(data) = fs::read(root.join(name)) {
                    effects.push((name.to_owned(), data));
                }
            }
            if tmp.is_dir() {
                effects.push(("scratch".into(), vec![]));
            }
            results.push(Observation {
                code: out.status.code(),
                stdout: out.stdout,
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                trace: fs::read_to_string(root.join("trace")).unwrap(),
                effects,
            });
        }
        let same = results[0] == results[1];
        println!("{mode} {same}");
        if !same {
            differences += 1;
            eprintln!(
                "{mode} original {:#?}\nreplacement {:#?}",
                results[0], results[1]
            );
        }
    }
    if differences != 0 {
        exit(1);
    }
}
