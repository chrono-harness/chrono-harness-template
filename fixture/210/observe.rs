use std::collections::BTreeMap;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{self, Command, Output},
};

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
fn hex(path: &OsStr) -> String {
    let mut out = String::from("\"");
    for byte in path.as_bytes() {
        out.push_str(&format!("\\x{byte:02x}"));
    }
    out.push('"');
    out
}
fn mock(name: &str, args: &[String]) {
    let root = env::current_dir().unwrap();
    let tools = root.join("bin");
    match name {
        "git" => println!("{SHA}"),
        "verus" => println!("Verus\n  Toolchain: 1.95.0-x86_64-unknown-linux-gnu"),
        "strace" if args == ["--version"] => println!("strace 6"),
        "strace" => {
            if env::var("PROBE_CASE").unwrap() == "failed proof" {
                eprintln!("proof failed");
                process::exit(7);
            }
            let output = root.join("out");
            let marker = format!("--dependency-file={}", output.join("link.d").display());
            let line = |exe: &str, argv: &[&str]| {
                format!(
                    "execve({}, [{}], 0x0 /* 5 vars */) = 0\n",
                    hex(tools.join(exe).as_os_str()),
                    argv.iter()
                        .map(|s| hex(OsStr::new(s)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let mut trace = line("cc", &["cc", &format!("-Wl,{marker}")]);
            trace += &line("collect2", &["collect2", &marker]);
            trace += &line("lld", &["ld.lld", "-flavor", "gnu", &marker]);
            trace += &format!(
                "openat(AT_FDCWD, {}, O_RDONLY) = 3\n",
                hex(tools.join("librustc_driver-test.so").as_os_str())
            );
            fs::write(output.join("trace.5"), trace).unwrap();
            fs::write(
                output.join("link.d"),
                format!(
                    "result: {} {}/gone.o\n",
                    tools.join("lib-é.a").display(),
                    root.join("stage").display()
                ),
            )
            .unwrap();
            match env::var("PROBE_CASE").unwrap().as_str() {
                "no traces" => {fs::remove_file(output.join("trace.5")).unwrap();}
                "missing link.d" => {fs::remove_file(output.join("link.d")).unwrap();}
                "missing link input" => {fs::write(output.join("link.d"),"result: /missing-library.so\n").unwrap();}
                "empty link.d" => {fs::write(output.join("link.d"),"").unwrap();}
                "bad link.d" => {fs::write(output.join("link.d"),"no colon\n").unwrap();}
                _=>{}
            }
            println!("proof ok");
        }
        "cc" | "ld.lld" => println!("{name} version"),
        "chrono-harness" | "chrono-judge-registration" => {
            let mut input = Vec::new();
            io::stdin().read_to_end(&mut input).unwrap();
            let count = if root.join(format!("out/{name}-1.stdin")).exists() {
                2
            } else {
                1
            };
            fs::write(root.join(format!("out/{name}-{count}.stdin")), input).unwrap();
            if name == "chrono-harness" {
                println!("{{\"Ok\":null}}");
                if env::var("PROBE_CASE").unwrap() == "no alias" {
                    println!(
                        r#"{{"Ok":{{"values":{{"selected":{{"environment":{{"inputs":[]}}}}}},"effective_path":"selected"}}}}"#
                    );
                } else {
                    println!(
                        r#"{{"Ok":{{"values":{{"selected":{{"environment":{{"inputs":[{{"id":"proof-link-cc","location":"/cc","length":2,"sha256":"000a","system_alias":"é"}}]}}}}}},"effective_path":"selected"}}}}"#
                    );
                }
            } else if count == 1 {
                println!(
                    r#"{{"system_aliases":{{"proof-link-cc":{{"alias":"é","sha256":"000a","length":2}}}}}}"#
                );
            } else {
                eprint!("/cc digest or length changed");
                process::exit(2);
            }
        }
        _ => panic!("{name} {args:?}"),
    }
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    if !root.is_dir() {
        return BTreeMap::new();
    }
    fs::read_dir(root)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (PathBuf::from(e.file_name()), fs::read(e.path()).unwrap())
        })
        .collect()
}
fn run(
    root: &Path,
    script: &Path,
    python: &Path,
    contents: &Path,
    case: &str,
) -> (Output, BTreeMap<PathBuf, Vec<u8>>) {
    if root.join("out").exists() {
        fs::remove_dir_all(root.join("out")).unwrap();
    }
    fs::copy(contents, script).unwrap();
    let output = Command::new(python)
        .args(["-B"])
        .arg(script)
        .args(["out", "stage", "proof.rs", "--flag-é"])
        .current_dir(root)
        .env("PATH", root.join("bin"))
        .env("PYTHON_COLORS", "0")
        .env("PROBE_CASE", case)
        .env_remove("TEMPLATE_COMMIT")
        .output()
        .unwrap();
    (output, files(&root.join("out")))
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let name = Path::new(&args[0]).file_name().unwrap().to_str().unwrap();
    if matches!(
        name,
        "git"
            | "verus"
            | "strace"
            | "cc"
            | "ld.lld"
            | "chrono-harness"
            | "chrono-judge-registration"
    ) {
        mock(name, &args[1..]);
        return;
    }
    let inputs: Vec<_> = args[1..].iter().map(PathBuf::from).collect();
    let [root, old, new, python] = &inputs[..] else {
        panic!("expected new directory, old, candidate, interpreter")
    };
    fs::create_dir(root).unwrap();
    let tools = root.join("bin");
    fs::create_dir(&tools).unwrap();
    fs::create_dir(root.join("stage")).unwrap();
    let me = env::current_exe().unwrap();
    // Install a regular file so both observers hash the same child bytes.
    for tool in [
        "git",
        "verus",
        "strace",
        "cc",
        "lld",
        "collect2",
        "chrono-harness",
        "chrono-judge-registration",
    ] {
        fs::hard_link(&me, tools.join(tool)).unwrap();
    }
    for lib in ["librustc_driver-test.so", "lib-é.a"] {
        fs::write(tools.join(lib), lib).unwrap();
    }
    let digest = env::var("PROBE_SHA256").unwrap();
    fs::create_dir(root.join(".chrono-harness")).unwrap();
    fs::write(root.join(".chrono-harness/config-linux-x86_64.json"),format!(r#"{{"tools":[{{"id":"verus","program":"bin/verus","version_argv":["--version"],"expected_version":"Verus\n  Toolchain: 1.95.0-x86_64-unknown-linux-gnu"}}],"environment":{{"inputs":[{{"location":"bin/verus","sha256":"{digest}"}}]}}}}"#)).unwrap();
    let command = root.join("observe_linux_link.py");
    symlink(
        new.parent().unwrap().join("link-observer"),
        root.join("link-observer"),
    )
    .unwrap();
    let mut failures = 0;
    for case in [
        "success",
        "no alias",
        "failed proof",
        "missing strace",
        "missing snapshot",
        "no traces", "missing link.d", "missing link input", "empty link.d", "bad link.d","missing judge",
    ] {
        let missing = match case {
            "missing judge" => Some("chrono-judge-registration"),
            "missing strace" => Some("strace"),
            "missing snapshot" => Some("chrono-harness"),
            _ => None,
        };
        if let Some(m) = missing {
            fs::remove_file(tools.join(m)).unwrap();
        }
        let a = run(root, &command, python, old, case);
        let b = run(root, &command, python, new, case);
        if let Some(m) = missing {
            fs::hard_link(&me, tools.join(m)).unwrap();
        }
        if a != b || (case == "success" || case == "no alias") && !a.0.status.success() {
            failures += 1;
            fs::write(root.join(format!("{case}-old.stderr")), &a.0.stderr).unwrap();
            fs::write(root.join(format!("{case}-new.stderr")), &b.0.stderr).unwrap();
            let diff: Vec<_> =
                a.1.keys()
                    .chain(b.1.keys())
                    .filter(|k| a.1.get(*k) != b.1.get(*k))
                    .collect();
            for key in &diff {
                let leaf = key.to_str().unwrap();
                if let Some(data) = a.1.get(*key) {
                    fs::write(root.join(format!("{case}-old-{leaf}")), data).unwrap();
                }
                if let Some(data) = b.1.get(*key) {
                    fs::write(root.join(format!("{case}-new-{leaf}")), data).unwrap();
                }
            }
            println!(
                "{case} {} vs {} files {:?} stderr_equal={}",
                a.0.status,
                b.0.status,
                diff,
                a.0.stderr == b.0.stderr
            );
        } else {
            println!("{case} {} {} identical artifacts", a.0.status, a.1.len());
        }
    }
    process::exit(i32::from(failures > 0));
}
