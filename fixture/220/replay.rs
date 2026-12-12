use std::env;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::{ffi::OsStrExt,fs::symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, exit};

fn double(name: &str, mode: &str) {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let stage = match name {
        "jq" if args[0] == "-cn" => "expected",
        "jq" if args.len() == 3 => "binding",
        "jq" => "selected",
        other => other,
    };
    let mut input=Vec::new();
    if stage=="selected" {std::io::stdin().read_to_end(&mut input).unwrap();}
    let mut trace=OpenOptions::new().append(true).create(true).open("trace").unwrap();
    writeln!(trace,"{stage} {args:?} {input:?}").unwrap();
    if mode==format!("fail-{stage}") { eprintln!("failed {stage}");exit(43); }
    let bytes: &[u8]=match stage {
        "readlink" if mode=="bad-link" => b"elsewhere",
        "readlink" if mode=="newline-link" => b"CLAUDE.md\n",
        "readlink" => b"CLAUDE.md",
        "mise" if mode=="raw" => b"\xfe!\n\n",
        "mise" => b"[1]\n\n",
        "selected" if mode=="off" => b"[]\n",
        "selected" => b"[1]\n",
        "binding" if mode=="mismatch" => b"[null,null]\n",
        "expected" | "binding" => b"[\"r\",\"b\"]\n",
        "client" => b"reminders\n",
        _ => unreachable!(),
    };
    std::io::stdout().write_all(bytes).unwrap();
}
fn main() {
    let exe=env::args_os().next().unwrap();
    let name=Path::new(&exe).file_name().unwrap();
    if let Ok(mode)=env::var("TEMPLATE_HOST_CASE") {
        double(name.to_str().unwrap(),&mode);
        return;
    }
    let args:Vec<_>=env::args_os().skip(1).collect();
    let original=fs::read(&args[0]).unwrap();
    let candidate=fs::read(&args[1]).unwrap();
    let binary=fs::canonicalize(&args[2]).unwrap();
    let root=PathBuf::from(&args[3]);
    fs::create_dir(&root).unwrap();
    let root=fs::canonicalize(root).unwrap();
    let bin=root.join("bin"); fs::create_dir(&bin).unwrap();
    let directory=root.join(".chrono-harness");
    let platform=if cfg!(target_os="macos") {"darwin"} else {"linux"};
    let dest=directory.join("verification/host").join(platform);
    fs::create_dir_all(&dest).unwrap(); symlink(binary,dest.join("template-host")).unwrap();
    let entry=".chrono-harness/check-template-host.sh";
    let modes=["ok","off","raw","bad-link","newline-link","mismatch","no-repo","no-base","no-client","empty-client","empty-repo","extra","miss-readlink","miss-mise","miss-jq","miss-client","fail-readlink","fail-mise","fail-selected","fail-binding","fail-expected","fail-client","absolute-missing"];
    let mut different=0;
    for mode in modes {
        for tool in ["readlink","mise","jq","client"] {
            let target=bin.join(tool);
            if target.is_symlink(){fs::remove_file(&target).unwrap();}
            if mode!=format!("miss-{tool}") {symlink(env::current_exe().unwrap(),target).unwrap();}
        }
        let argv: &[&str] = match mode {
            "no-repo"=>&[], "no-base"=>&["r"], "no-client"=>&["r","b"],
            "empty-client"=>&["r","b",""], "empty-repo"=>&["","b","client"],
            "extra"=>&["r","b","client","ignored"],"absolute-missing"=>&["r","b","./missing/file"],
            _=>&["r","b","client"],
        };
        let mut observations=Vec::new();
        for source in [&original,&candidate] {
            fs::write(root.join(entry),source).unwrap();
            fs::write(root.join("trace"),[]).unwrap();
            let out=Command::new("/bin/sh").arg(entry).args(argv).current_dir(&root).env("TEMPLATE_HOST_CASE",mode).env("PATH",&bin).output().unwrap();
            observations.push((out.status.code(),out.stdout,out.stderr,fs::read(root.join("trace")).unwrap()));
        }
        let same=observations[0]==observations[1]; println!("{mode} {same}");
        if !same {different+=1; for (status,stdout,stderr,trace) in observations {eprintln!("{mode} {status:?} {stdout:?} {} {}",OsStr::from_bytes(&stderr).to_string_lossy(),OsStr::from_bytes(&trace).to_string_lossy());} }
    }
    if different>0 {exit(1)}
}
