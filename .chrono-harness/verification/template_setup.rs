mod ci_bootstrap;
#[cfg(template_ci_bootstrap)]
#[verifier::external]
mod ci_bootstrap_io;
#[cfg(any(template_host, template_ci_bootstrap))]
#[verifier::external]
mod host_io;
#[allow(dead_code)]
#[path = "link-observer/src/policy.rs"]
mod link_observation_policy;
#[path = "link-observer/src/public_case.rs"]
mod public_case;

use vstd::prelude::*;

verus! {

enum Bootstrap {
    ActionFixed,
    TemporaryFixed,
    InstalledFixed,
    InstalledDynamic,
}

fn bootstrap(action: bool, disabled: bool, selected: bool) -> (source: Bootstrap)
    ensures
        (source is ActionFixed) == action,
        (source is TemporaryFixed) == (!action && disabled),
        (source is InstalledFixed) == (!action && !disabled && !selected),
        (source is InstalledDynamic) == (!action && !disabled && selected),
{
    if action {
        Bootstrap::ActionFixed
    } else if disabled {
        Bootstrap::TemporaryFixed
    } else if selected {
        Bootstrap::InstalledDynamic
    } else {
        Bootstrap::InstalledFixed
    }
}

fn selection_index(linux: bool) -> (index: u8)
    ensures index == if linux { 1u8 } else { 2u8 },
{
    if linux { 1 } else { 2 }
}

enum Next {
    RejectChecksum,
    Prepare,
    InitializeRetention,
    Finish,
}

fn next(checksum_matches: bool, prepared: bool, has_retention: bool) -> (action: Next)
    ensures
        (action is RejectChecksum) == !checksum_matches,
        (action is Prepare) == (checksum_matches && !prepared),
        (action is InitializeRetention) == (checksum_matches && prepared && has_retention),
        (action is Finish) == (checksum_matches && prepared && !has_retention),
{
    if !checksum_matches {
        Next::RejectChecksum
    } else if !prepared {
        Next::Prepare
    } else if has_retention {
        Next::InitializeRetention
    } else {
        Next::Finish
    }
}

enum HostObservation {
    Link(bool),
    Requests(bool),
    Binding(bool),
}

#[derive(PartialEq, Eq)]
enum HostCheck {
    RejectLink,
    ReadRequests,
    SkipPr,
    ReadBinding,
    RejectBinding,
    ReadReminders,
}

fn host_check(observation: HostObservation) -> (action: HostCheck)
    ensures
        (action is RejectLink) == (observation == HostObservation::Link(false)),
        (action is ReadRequests) == (observation == HostObservation::Link(true)),
        (action is SkipPr) == (observation == HostObservation::Requests(false)),
        (action is ReadBinding) == (observation == HostObservation::Requests(true)),
        (action is RejectBinding) == (observation == HostObservation::Binding(false)),
        (action is ReadReminders) == (observation == HostObservation::Binding(true)),
{
    match observation {
        HostObservation::Link(true) => HostCheck::ReadRequests,
        HostObservation::Link(false) => HostCheck::RejectLink,
        HostObservation::Requests(true) => HostCheck::ReadBinding,
        HostObservation::Requests(false) => HostCheck::SkipPr,
        HostObservation::Binding(true) => HostCheck::ReadReminders,
        HostObservation::Binding(false) => HostCheck::RejectBinding,
    }
}

fn link_action(link: &[u8]) -> (action: HostCheck)
    ensures (action is ReadRequests) == (link@ == vstd::utf8::encode_utf8("CLAUDE.md"@)),
            (action is RejectLink) == (link@ != vstd::utf8::encode_utf8("CLAUDE.md"@)),
{
    host_check(HostObservation::Link(public_case::same_bytes(link, "CLAUDE.md".as_bytes())))
}

fn request_action(request: &[u8]) -> (action: HostCheck)
    ensures (action is SkipPr) == (request@ == vstd::utf8::encode_utf8("[]"@)),
            (action is ReadBinding) == (request@ != vstd::utf8::encode_utf8("[]"@)),
{
    host_check(HostObservation::Requests(!public_case::same_bytes(request, "[]".as_bytes())))
}

fn binding_action(actual: &[u8], expected: &[u8]) -> (action: HostCheck)
    ensures (action is ReadReminders) == (actual@ == expected@),
            (action is RejectBinding) == (actual@ != expected@),
{
    host_check(HostObservation::Binding(public_case::same_bytes(actual, expected)))
}

fn boundary_expectations() {
    let action = bootstrap(true, false, true);
    assert(action is ActionFixed);
    let disabled_with_selection = bootstrap(false, true, true);
    assert(disabled_with_selection is TemporaryFixed);
    let disabled_without_selection = bootstrap(false, true, false);
    assert(disabled_without_selection is TemporaryFixed);
    let installed_pinned = bootstrap(false, false, false);
    assert(installed_pinned is InstalledFixed);
    let installed_selected = bootstrap(false, false, true);
    assert(installed_selected is InstalledDynamic);
    let linux = selection_index(true);
    let macos = selection_index(false);
    assert(linux == 1 && macos == 2);

    let bad_checksum = next(false, false, true);
    assert(bad_checksum is RejectChecksum);
    let verified = next(true, false, true);
    assert(verified is Prepare);
    let enabled = next(true, true, true);
    assert(enabled is InitializeRetention);
    let absent = next(true, true, false);
    assert(absent is Finish);
}

}

// The emitter projects the proved actions into POSIX and mise syntax. System
// commands provide observations and set -e propagates their original failures.
#[verifier::external]
fn emit_setup() {
    print!(r##"#!/bin/sh
# Generated by .chrono-harness/verification/template_setup.rs.
set -eu

key="tools.\"http:chrono-host-bootstrap\".platforms.${{1:?missing mise platform}}.checksum"
scratch=$(mktemp -d /tmp/chrono-template.XXXXXXXX)
trap 'rm -rf -- "$scratch"' EXIT
trap 'exit 1' HUP INT TERM
disabled=$(mise settings get disable_tools)
case "$#:$disabled" in
"##);
    match bootstrap(true, false, false) {
        Bootstrap::ActionFixed => print!(r##"    3:*)
        executable=$2
        mise config get --file "$3" "$key" > "$scratch/pin"
        ;;
    1:*) ;;
    *) echo 'expected a platform and optional Action executable and recipe' >&2; exit 2 ;;
esac
if [ "$#" -eq 1 ]; then
case "$disabled" in
"##),
        _ => unreachable!(),
    }
    for disabled in [true, false] {
        match bootstrap(false, disabled, false) {
            Bootstrap::TemporaryFixed => print!(r##"    *'"http:chrono-host-bootstrap"'*|*'"chrono-host-bootstrap"'*)
        cp .config/mise/conf.d/chrono-harness.toml "$scratch/mise.toml"
        mise config get --file "$scratch/mise.toml" "$key" > "$scratch/pin"
        MISE_TRUSTED_CONFIG_PATHS="$scratch${{MISE_TRUSTED_CONFIG_PATHS:+:$MISE_TRUSTED_CONFIG_PATHS}}" \
            MISE_DISABLE_TOOLS= mise -C "$scratch" install-into http:chrono-host-bootstrap "$scratch/once"
        executable="$scratch/once/chrono-host-bootstrap"
        ;;
"##),
            Bootstrap::InstalledFixed | Bootstrap::InstalledDynamic => print!(r##"    *)
        mise vars template_bootstrap_checksum > "$scratch/pin"
        executable=$(mise which chrono-host-bootstrap)
        ;;
"##),
            Bootstrap::ActionFixed => unreachable!(),
        }
    }
    print!(r##"esac
fi

if command -v sha256sum >/dev/null 2>&1; then
    digest_record=$(sha256sum < "$executable")
else
    digest_record=$(shasum -a 256 < "$executable")
fi
if printf 'sha256:%s\n' "${{digest_record%% *}}" | cmp -s - "$scratch/pin"; then
"##);
    for matches in [true, false] {
        match next(matches, false, false) {
            Next::Prepare => println!(r##"    template_repository=$(jq -er '.template_branch_binding.template_repository' .chrono-harness/ci/github.json)
    "$executable" prepare-template --template-repository "$template_repository"
else"##),
            Next::RejectChecksum => print!(r##"    echo 'template setup executable checksum differs from the mise pin' >&2
    exit 2
"##),
            Next::Finish | Next::InitializeRetention => unreachable!(),
        }
    }
    println!("fi\nif [ -f .chrono-harness/setup-check-retention.sh ]; then");
    for has_retention in [true, false] {
        match next(true, true, has_retention) {
            Next::InitializeRetention => println!("    sh .chrono-harness/setup-check-retention.sh"),
            Next::Finish => (),
            Next::RejectChecksum | Next::Prepare => unreachable!(),
        }
    }
    println!("fi");
}

#[verifier::external]
fn emit_mise() {
    print!(r##"# Generated by .chrono-harness/verification/template_setup.rs.
[vars]
# Read the checksum after installation, when the new selection is available.
template_bootstrap_checksum = """
"##);
    for selected in [true, false] {
        match bootstrap(false, false, selected) {
            Bootstrap::InstalledDynamic => {
                println!("{{%- if vars.selected_chrono_host_bootstrap is defined and vars.selected_chrono_host_bootstrap -%}}");
                println!("  {{%- set selection = read_toml(path=vars.chrono_selection) -%}}");
                println!(
                    "  {{%- if os() == \"linux\" -%}}{{{{ selection[\"chrono-host-bootstrap\"][{}] }}}}\n  {{%- else -%}}{{{{ selection[\"chrono-host-bootstrap\"][{}] }}}}{{%- endif -%}}",
                    selection_index(true), selection_index(false)
                );
            }
            Bootstrap::InstalledFixed => print!(r##"{{%- elif vars.chrono_pins is defined -%}}
  {{%- set pins = read_toml(path=vars.chrono_pins) -%}}
  {{%- set platform = os() ~ "-" ~ arch() -%}}
  {{%- if "http:chrono-host-bootstrap" in pins.tools -%}}
    {{{{- pins.tools["http:chrono-host-bootstrap"].platforms[platform].checksum -}}}}
  {{%- endif -%}}
{{%- endif -%}}
"""
"##),
            Bootstrap::TemporaryFixed | Bootstrap::ActionFixed => unreachable!(),
        }
    }
    print!(r##"
[tasks.harness-setup]
description = "Install selected tools and prepare this checkout"
run = ["sh .chrono-harness/install-tools.sh", "sh .chrono-harness/setup.sh {{{{ os() }}}}-{{{{ arch() }}}}", "sh .chrono-harness/ci/bootstrap.sh --installed"]
"##);
}

#[verifier::external]
fn emit_host_check() {
    print!(r##"#!/bin/sh
# Generated by .chrono-harness/verification/template_setup.rs.
case "$(/usr/bin/uname -s)" in
    Darwin) platform=darwin ;;
    Linux) platform=linux ;;
    *) echo 'Unsupported installation platform.' >&2; exit 1 ;;
esac
exec "$(/usr/bin/dirname "$0")/verification/host/$platform/template-host" "$0" "$@"
"##);
}

#[verifier::external]
fn compare_projections(stage: &std::path::Path) {
    let projections: [(&str, &[u8]); 3] = [
        ("setup.sh", include_bytes!("../setup.sh")),
        ("template-bootstrap.toml", include_bytes!("../../.config/mise/conf.d/template-bootstrap.toml")),
        ("check-template-host.sh", include_bytes!("../check-template-host.sh")),
    ];
    for (name, checked_in) in projections {
        let expected = std::fs::read(stage.join(name)).expect("read generated projection");
        if expected != checked_in {
            let offset = expected.iter().zip(checked_in).take_while(|(a, b)| a == b).count();
            eprintln!("{name} differs from its generated projection at byte {offset}");
            std::process::exit(1);
        }
    }
}

#[cfg(template_host)]
#[verifier::external]
fn main() { std::process::exit(host_io::check()); }

#[cfg(template_ci_bootstrap)]
#[verifier::external]
fn main() { std::process::exit(ci_bootstrap_io::check()); }

#[cfg(not(any(template_host, template_ci_bootstrap)))]
#[verifier::external]
fn main() {
    boundary_expectations();
    match std::env::args().nth(1).as_deref() {
        Some("--compare") => {
            let path = std::env::args_os().nth(2).expect("projection directory");
            compare_projections(std::path::Path::new(&path));
        }
        Some("--mise") => emit_mise(),
        Some("--host-check") => emit_host_check(),
        _ => emit_setup(),
    }
}
