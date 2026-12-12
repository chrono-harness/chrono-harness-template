use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const ENTRY: &str = ".chrono-harness/verification/check.sh";
const TARGETS: [&str; 3] = [
    ".chrono-harness/setup.sh",
    ".config/mise/conf.d/template-bootstrap.toml",
    ".chrono-harness/check-template-host.sh",
];
extern "C" {
    fn getppid() -> i32;
    fn kill(pid: i32, signal: i32) -> i32;
}
fn mock(name: &str, case: &str) {
    let args: Vec<_> = env::args().skip(1).collect();
    let root = PathBuf::from(env::var_os("CASE_ROOT").unwrap());
    let stage = root.join("scratch space");
    let kind = match name {
        "mise" if args[2] == "cargo" => &args[4],
        "mise" if args[2] == "verus" => "verus",
        "mise" => "observe",
        "template-setup" => match args.first().map(String::as_str) {
            None => "emit-setup",
            Some("--mise") => "emit-mise",
            Some("--host-check") => "emit-host",
            Some("--compare") => "compare",
            _ => unreachable!(),
        },
        "cp" => match args[1].as_str() {
            v if v == TARGETS[0] => "copy-setup",
            v if v == TARGETS[1] => "copy-mise",
            _ => "copy-host",
        },
        v => v,
    };
    let mut trace = OpenOptions::new()
        .append(true)
        .open(root.join("trace"))
        .unwrap();
    let cargo = env::var_os("CARGO_TARGET_DIR");
    let cwd = env::current_dir().unwrap();
    writeln!(trace, "{kind} {args:?} {cwd:?} {cargo:?}").unwrap();
    if kind == "test" && case.starts_with("signal-") {
        let n = match case {
            "signal-hup" => 1,
            "signal-int" => 2,
            _ => 15,
        };
        unsafe {
            kill(getppid(), n);
        }
    }
    if case.strip_prefix("fail-") == Some(kind)
        || case == format!("write-fail-{kind}")
        || case == format!("observe-fail-{kind}")
    {
        println!("out {kind}");
        eprintln!("err {kind}");
        exit(42);
    }
    if kind == "rm" && case == "fail-cleanup-invalid" {
        eprintln!("failed rm");
        exit(42);
    }
    match kind {
        "dirname" => {
            if case == "bad-dirname" {
                println!("/does/not/exist/here")
            } else {
                println!("{}", Path::new(&args[0]).parent().unwrap().display());
            }
        }
        "mktemp" => {
            fs::create_dir(&stage).unwrap();
            println!("{}", stage.display());
        }
        "verus" | "observe" => {
            symlink(env::current_exe().unwrap(), stage.join("template-setup")).unwrap();
            if case == "redirect-host" {
                fs::create_dir(stage.join("check-template-host.sh")).unwrap();
            }
        }
        "test" | "build" => println!("ok {kind}"),
        "emit-setup" | "emit-host" | "emit-mise" => println!("content {kind}"),
        "compare" => {
            for n in [
                "setup.sh",
                "template-bootstrap.toml",
                "check-template-host.sh",
            ] {
                write!(trace, "{n}: {:?}", fs::read(stage.join(n)).unwrap()).unwrap();
            }
            println!("equal");
        }
        "copy-setup" | "copy-mise" | "copy-host" => {
            fs::copy(&args[0], &args[1]).unwrap();
        }
        "rm" => {
            let mut names = fs::read_dir(&stage)
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect::<Vec<_>>();
            names.sort();
            writeln!(trace, "staged {names:?}").unwrap();
            fs::remove_dir_all(&stage).unwrap();
        }
        _ => unreachable!(),
    }
}
#[derive(Debug, PartialEq)]
struct Observation {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    trace: String,
    files: Vec<Vec<u8>>,
    stage: bool,
}
fn observe(root: &Path, source: &[u8], case: &str) -> Observation {
    fs::write(root.join(ENTRY), source).unwrap();
    fs::write(root.join("trace"), b"").unwrap();
    for dst in TARGETS {
        fs::write(root.join(dst), format!("old {dst}")).unwrap();
    }
    let stage = root.join("scratch space");
    if stage.exists() {
        fs::remove_dir_all(&stage).unwrap();
    }
    let tools = root.join("tools");
    for name in ["dirname", "mktemp", "mise", "rm", "cp"] {
        let dest = tools.join(name);
        if dest.is_symlink() {
            fs::remove_file(&dest).unwrap();
        }
        if case != format!("missing-{name}") {
            symlink(env::current_exe().unwrap(), dest).unwrap();
        }
    }
    let args: Vec<&str> =
        if case.starts_with("observe-") || case.starts_with("signal-") || case == "observe" {
            vec!["--observe-linux", "observation dir"]
        } else if case == "missing-output" {
            vec!["--observe-linux"]
        } else if case == "empty-output" {
            vec!["--observe-linux", ""]
        } else if case == "invalid" || case == "fail-cleanup-invalid" {
            vec!["--bad"]
        } else if case == "extra" {
            vec!["--write", "ignored", "rest"]
        } else if case == "write" || case.starts_with("write-") || case == "missing-cp" {
            vec!["--write"]
        } else if case == "empty" {
            vec!["", "unused"]
        } else {
            vec![]
        };
    let mut c = Command::new("/bin/sh");
    c.arg(if case == "external" {
        root.join(ENTRY).into_os_string()
    } else {
        ENTRY.into()
    })
    .args(args)
    .current_dir(if case == "external" {
        root.join("outside")
    } else {
        root.to_owned()
    })
    .env("CASE_ROOT", root)
    .env("CASE_NAME", case)
    .env("PATH", &tools)
    .env("RUNNER_TEMP", root.join("runner tmp"))
    .env("TMPDIR", root.join("tmpdir"))
    .env_remove("CARGO_TARGET_DIR");
    if case == "tmpdir" {
        c.env("RUNNER_TEMP", "");
    }
    if case == "fallback" {
        c.env("RUNNER_TEMP", "").env("TMPDIR", "");
    }
    let o = c.output().unwrap();
    Observation {
        code: o.status.code(),
        stdout: o.stdout,
        stderr: o.stderr,
        trace: fs::read_to_string(root.join("trace")).unwrap(),
        files: TARGETS
            .iter()
            .map(|d| fs::read(root.join(d)).unwrap())
            .collect(),
        stage: stage.exists(),
    }
}
fn main() {
    if let Ok(case) = env::var("CASE_NAME") {
        let argv = env::args_os().next().unwrap();
        return mock(
            Path::new(&argv).file_name().unwrap().to_str().unwrap(),
            &case,
        );
    }
    let a: Vec<_> = env::args_os().skip(1).collect();
    let old = fs::read(&a[0]).unwrap();
    let new = fs::read(&a[1]).unwrap();
    let root = PathBuf::from(&a[3]);
    fs::create_dir(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    for dir in [
        ".chrono-harness/verification",
        ".config/mise/conf.d",
        "outside",
        "tools",
    ] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let host = root
        .join(".chrono-harness/verification/host")
        .join(if cfg!(target_os = "macos") {
            "darwin"
        } else {
            "linux"
        });
    fs::create_dir_all(&host).unwrap();
    symlink(fs::canonicalize(&a[2]).unwrap(), host.join("template-host")).unwrap();
    let cases = [
        "compare",
        "empty",
        "write",
        "extra",
        "observe",
        "missing-output",
        "empty-output",
        "invalid",
        "external",
        "tmpdir",
        "fallback",
        "bad-dirname",
        "missing-mktemp",
        "missing-mise",
        "missing-cp",
        "missing-rm",
        "fail-mktemp",
        "fail-verus",
        "observe-fail-test",
        "observe-fail-build",
        "observe-fail-observe",
        "fail-emit-setup",
        "fail-emit-mise",
        "fail-emit-host",
        "fail-compare",
        "write-fail-copy-setup",
        "write-fail-copy-mise",
        "write-fail-copy-host",
        "fail-rm",
        "fail-cleanup-invalid",
        "redirect-host",
        "signal-hup",
        "signal-int",
        "signal-term",
    ];
    let mut fails = 0;
    for case in cases {
        let original = observe(&root, &old, case);
        let candidate = observe(&root, &new, case);
        let ok = original == candidate;
        println!("{case} {}", if ok { "pass" } else { "FAIL" });
        if !ok {
            fails += 1;
            eprintln!("{case}\noriginal {original:#?}\ncandidate {candidate:#?}");
        }
    }
    if fails > 0 {
        exit(1)
    }
}
