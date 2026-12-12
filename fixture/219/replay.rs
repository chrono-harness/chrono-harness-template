use std::env;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::{
    ffi::OsStrExt,
    fs::{symlink, PermissionsExt},
};
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const SCRIPT: &str = ".chrono-harness/ci/bootstrap.sh";
const BIN: &str = ".chrono-harness/bin";
const NAMES: &[&str] = &[
    "mise",
    "jq",
    "uname",
    "mkdir",
    "ln",
    "chmod",
    "mktemp",
    "curl",
    "sha256sum",
    "chrono-ci",
];
fn double(name: &str, mode: &str) {
    let args: Vec<_> = env::args().skip(1).collect();
    let stage = match name {
        "mise" => args[0].as_str(),
        "uname" => {
            if args[0] == "-s" {
                "system"
            } else {
                "arch"
            }
        }
        "jq" if args[0] == "-er" && args[1] == "--arg" => "config",
        "jq" if args[0] == "-er" && args[1] == "length" => "length",
        "jq" if args[0] == "-er" => "profile",
        "jq" if args[1].starts_with(".policy") => "extra",
        "jq" => "programs",
        "chrono-ci" => "generate",
        other => other,
    };
    let root = PathBuf::from(env::var_os("CASE_ROOT").unwrap());
    let mut input = Vec::new();
    if stage == "length" || stage == "sha256sum" {
        io::stdin().read_to_end(&mut input).unwrap();
    }
    let mut trace = OpenOptions::new()
        .append(true)
        .open(root.join("trace"))
        .unwrap();
    writeln!(trace, "{stage} {args:?} {input:?}").unwrap();
    if mode.ends_with(&format!("fail-{stage}")) {
        if stage == "length" && mode.starts_with("zero-") {
            println!("0");
        }
        if stage == "system" {
            println!("Linux");
        }
        if stage == "bin-paths" {
            println!("partial-bin");
        }
        eprintln!("failed {stage}");
        exit(42);
    }
    match stage {
        "mktemp" => {
            let dir = root.join("manager");
            fs::create_dir(&dir).unwrap();
            println!("{}", dir.display());
        }
        "curl" => {
            symlink(env::current_exe().unwrap(), args.last().unwrap()).unwrap();
        }
        "chmod" => {}
        "sha256sum" => println!("mise: OK"),
        "mkdir" => fs::create_dir_all(&args[1]).unwrap(),
        "system" => println!(
            "{}",
            if mode == "unsupported" {
                "FreeBSD"
            } else if mode == "linux" {
                "Linux"
            } else {
                "Darwin"
            }
        ),
        "arch" => println!(
            "{}",
            if mode == "linux" || mode == "fail-system" {
                "x86_64"
            } else {
                "arm64"
            }
        ),
        "config" => println!("selected config.json"),
        "profile" => println!("standalone profile.json"),
        "programs" => match mode {
            "empty" => (),
            "hosted-invalid" | "partial-invalid" => println!("{BIN}/chrono-ci\n{BIN}/oops/nested"),
            "dot" => println!("{BIN}/."),
            "dotdot" => println!("{BIN}/.."),
            "no-name" => println!("{BIN}/"),
            "backslash" => println!("{BIN}/a\\nb/nested"),
            "no-ci" => println!("{BIN}/chrono-harness"),
            _ => println!("{BIN}/chrono-ci\n{BIN}/chrono-harness"),
        },
        "extra" => println!("{BIN}/chrono-ci\n{BIN}/another"),
        "trust" | "install" => (),
        "ls" => println!(r#"["{}"]"#, args[3]),
        "length" => println!(
            "{}",
            if mode == "skip-runner" && String::from_utf8_lossy(&input).contains("harness") {
                "0"
            } else {
                "1"
            }
        ),
        "which" => println!("{}", root.join("tools").join(&args[1]).display()),
        "ln" => {
            let target = Path::new(&args[2]);
            if target.is_symlink() {
                fs::remove_file(target).unwrap();
            }
            symlink(&args[1], target).unwrap();
        }
        "generate" => println!("generated"),
        "bin-paths" => println!("/mise/bin\n/mise/tools"),
        other => panic!("unhandled {other}"),
    }
}
#[derive(PartialEq, Debug)]
struct Observed {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    trace: String,
    links: Vec<(String, String)>,
    path: Option<Vec<u8>>,
    manager: bool,
}
fn run(root: &Path, mode: &str, source: &[u8]) -> Observed {
    fs::write(root.join(SCRIPT), source).unwrap();
    fs::write(root.join("trace"), "").unwrap();
    let bin = root.join(BIN);
    if bin.exists() {
        fs::remove_dir_all(&bin).unwrap();
    }
    if root.join("manager").exists() {
        fs::remove_dir_all(root.join("manager")).unwrap();
    }
    let path = root.join("actions path");
    fs::write(&path, b"old\n").unwrap();
    let tools = root.join("tools");
    if tools.exists() {
        fs::remove_dir_all(&tools).unwrap();
    }
    fs::create_dir(&tools).unwrap();
    for &tool in NAMES {
        if (tool == "mise" && mode.starts_with("cold")) || mode == format!("missing-{tool}") {
            continue;
        }
        symlink(env::current_exe().unwrap(), tools.join(tool)).unwrap();
    }
    if mode == "occupied" || mode == "dangling" || mode == "directory" {
        fs::create_dir_all(&bin).unwrap();
        let second = bin.join("chrono-harness");
        match mode {
            "occupied" => fs::write(second, b"keep").unwrap(),
            "directory" => fs::create_dir(second).unwrap(),
            _ => symlink("old missing", second).unwrap(),
        }
    }
    let mut command = Command::new("/bin/sh");
    command
        .arg(SCRIPT)
        .current_dir(root)
        .env("CASE_ROOT", root)
        .env("CASE_MODE", mode)
        .env("PATH", &tools)
        .env("GITHUB_PATH", &path)
        .env("PWD", root)
        .env("RUNNER_TEMP", root)
        .env_remove("GITHUB_ACTIONS")
        .env_remove("GITHUB_JOB");
    if mode.starts_with("hosted") || mode.starts_with("cold") {
        command.env("GITHUB_ACTIONS", "true");
    }
    if mode.contains("standalone") {
        command.env("GITHUB_JOB", "standalone");
    }
    if mode == "hosted-extra" {
        command.args(["unexpected", "--installed"]);
    } else if mode == "hosted-installed" {
        command.arg("--installed");
    } else if mode == "extra" {
        command.args(["--installed", "anything"]);
    } else if !mode.starts_with("hosted") && !mode.starts_with("cold") && mode != "none" {
        command.arg("--installed");
    }
    if mode == "no-path" || mode == "cold-no-path" {
        command.env_remove("GITHUB_PATH");
    }
    if mode == "bad-path" {
        command.env("GITHUB_PATH", root.join("no/path"));
    }
    if mode == "cold-no-temp" {
        command.env_remove("RUNNER_TEMP");
    }
    let a = command.output().unwrap();
    let mut links = Vec::new();
    if bin.is_dir() {
        for ent in fs::read_dir(&bin).unwrap() {
            let e = ent.unwrap();
            let ty = e.file_type().unwrap();
            links.push((
                e.file_name().into_string().unwrap(),
                if ty.is_symlink() {
                    format!("link {}", fs::read_link(e.path()).unwrap().display())
                } else if ty.is_file() {
                    format!("file {:?}", fs::read(e.path()).unwrap())
                } else {
                    "dir".to_owned()
                },
            ));
        }
        links.sort();
    }
    Observed {
        code: a.status.code(),
        stdout: a.stdout,
        stderr: a.stderr,
        trace: fs::read_to_string(root.join("trace")).unwrap(),
        links,
        path: fs::read(path).ok(),
        manager: root.join("manager/mise").is_symlink(),
    }
}
fn main() {
    if let Some(mode) = env::var_os("CASE_MODE") {
        let name = env::args_os().next().unwrap();
        double(
            Path::new(&name).file_name().unwrap().to_str().unwrap(),
            mode.to_str().unwrap(),
        );
        return;
    }
    let a: Vec<_> = env::args_os().skip(1).collect();
    let original = fs::read(&a[0]).unwrap();
    let candidate = fs::read(&a[1]).unwrap();
    let root = PathBuf::from(&a[3]);
    fs::create_dir(&root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let platform = if cfg!(target_os = "linux") {
        "linux"
    } else {
        "darwin"
    };
    let dir = root
        .join(".chrono-harness/verification/host")
        .join(platform);
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir(root.join(".chrono-harness/ci")).unwrap();
    symlink(fs::canonicalize(&a[2]).unwrap(), dir.join("ci-bootstrap")).unwrap();
    let modes = [
        "installed",
        "extra",
        "none",
        "linux",
        "unsupported",
        "hosted",
        "hosted-standalone",
        "hosted-extra",
        "hosted-installed",
        "empty",
        "hosted-invalid",
        "partial-invalid",
        "no-name",
        "dot",
        "dotdot",
        "backslash",
        "occupied",
        "directory",
        "dangling",
        "no-ci",
        "skip-runner",
        "no-path",
        "bad-path",
        "fail-which",
        "fail-ls",
        "fail-length",
        "zero-fail-length",
        "fail-ln",
        "fail-bin-paths",
        "fail-generate",
        "fail-config",
        "fail-programs",
        "fail-system",
        "hosted-fail-install",
        "hosted-fail-trust",
        "hosted-standalone-fail-profile",
        "hosted-standalone-fail-extra",
        "missing-jq",
        "missing-uname",
        "missing-ln",
        "cold",
        "cold-no-temp",
        "cold-no-path",
        "cold-fail-mktemp",
        "cold-fail-curl",
        "cold-fail-sha256sum",
        "cold-fail-chmod",
    ];
    let mut fails = 0;
    for mode in modes {
        let old = run(&root, mode, &original);
        let new = run(&root, mode, &candidate);
        println!("{mode} {}", if old == new { "pass" } else { "FAIL" });
        if old != new {
            fails += 1;
            eprintln!("{mode}\noriginal {old:#?}\ncandidate {new:#?}");
        }
    }
    if fails > 0 {
        exit(1)
    }
}
