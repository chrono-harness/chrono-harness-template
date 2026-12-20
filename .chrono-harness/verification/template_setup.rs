mod proof_driver;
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

// Match the two quoted mise settings exactly, including non-UTF-8 surroundings.
spec fn contains_record(text: Seq<u8>, pattern: Seq<u8>) -> bool {
    pattern.len() == 0 || exists|i: int| 0 <= i && i + pattern.len() <= text.len()
        && #[trigger] text.subrange(i, i + pattern.len()) == pattern
}

fn includes_bytes(text: &[u8], pattern: &[u8]) -> (found: bool)
    ensures found == contains_record(text@, pattern@),
{
    if pattern.len() == 0 { return true; }
    if pattern.len() > text.len() { return false; }
    let last = text.len() - pattern.len();
    let mut index = 0;
    while index <= last
        invariant index <= last + 1,
            last == text.len() - pattern.len(),
            pattern.len() > 0,
            forall|i: int| 0 <= i < index ==>
                #[trigger] text@.subrange(i, i + pattern.len()) != pattern@,
        decreases last + 1 - index,
    {
        if public_case::same_bytes(vstd::slice::slice_subrange(text, index, index + pattern.len()), pattern) {
            return true;
        }
        index += 1;
    }
    false
}

fn disabled_bootstrap(text: &[u8]) -> (disabled: bool)
    ensures disabled == (contains_record(text@, vstd::utf8::encode_utf8("\"http:chrono-host-bootstrap\""@))
            || contains_record(text@, vstd::utf8::encode_utf8("\"chrono-host-bootstrap\""@))),
{
    includes_bytes(text, "\"http:chrono-host-bootstrap\"".as_bytes())
        || includes_bytes(text, "\"chrono-host-bootstrap\"".as_bytes())
}

fn setup_source(count: usize, disabled: bool) -> (source: Option<Bootstrap>)
    ensures source.is_some() == (count == 1 || count == 3),
        source.is_some() ==> ((source.unwrap() is ActionFixed) == (count == 3)),
        source.is_some() ==> ((source.unwrap() is TemporaryFixed) == (count == 1 && disabled)),
        source.is_some() ==> ((source.unwrap() is InstalledFixed) == (count == 1 && !disabled)),
{
    if count == 1 || count == 3 { Some(bootstrap(count == 3, disabled, false)) } else { None }
}

fn digest_end(record: &[u8]) -> (end: usize)
    ensures end <= record.len(),
        forall|i: int| 0 <= i < end ==> record@[i] != 32u8,
        end < record.len() ==> record@[end as int] == 32u8,
{
    let mut end = 0;
    while end < record.len()
        invariant end <= record.len(), forall|i: int| 0 <= i < end ==> record@[i] != 32u8,
        decreases record.len() - end,
    {
        if record[end] == 32u8 { return end; }
        end += 1;
    }
    end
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

enum Projection { Compare, Mise, Host, Setup }

fn projection(argument: &str) -> (result: Projection)
    ensures
        (result is Compare) == (argument@ == "--compare"@),
        (result is Mise) == (argument@ == "--mise"@),
        (result is Host) == (argument@ == "--host-check"@),
        (result is Setup) == (argument@ != "--compare"@ && argument@ != "--mise"@ && argument@ != "--host-check"@),
{
    if str::eq(argument, "--compare") { Projection::Compare }
    else if str::eq(argument, "--mise") { Projection::Mise }
    else if str::eq(argument, "--host-check") { Projection::Host }
    else { Projection::Setup }
}

#[cfg(verus_keep_ghost)]
fn boundary_expectations() {
    let version = link_observation_policy::declaration_key("expected_version", true);
    let digest = link_observation_policy::declaration_key("sha256", false);
    let length = link_observation_policy::declaration_key("length", false);
    let location = link_observation_policy::declaration_key("location", false);
    let existing = link_observation_policy::declared_input(true, location);
    let missing = link_observation_policy::declared_input(false, location);
    let pinned = link_observation_policy::declared_input(true, digest);
    assert(!version && !digest && !length && existing && !missing && !pinned);
    let projection_case = projection("--compare");
    let other = projection("--compare-extra");
    let failed = proof_driver::next(proof_driver::Mode::Write, proof_driver::Step::Compile, false);
    assert(projection_case is Compare && other is Setup && failed is Failed);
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

#[verifier::external]
// verus-boundary 7b27101b95e5aa8ecb4ac69a94422aaebc885839aa06c97131130dddfe6f8f7f Writes the registered setup launcher with the setup argument.
fn emit_setup() {
    emit_host_launcher("--setup ");
}

#[verifier::external]
// verus-boundary f2eef5a96b0572f8760fcd34fad4997d889d6c86c62a37dea6b7769874502560 Serializes mise TOML for the bootstrap and selection_index decisions.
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
run = [
    "sh .chrono-harness/install-tools.sh",
    "sh .chrono-harness/setup.sh {{{{ os() }}}}-{{{{ arch() }}}}",
    "sh .chrono-harness/ci/bootstrap.sh --installed",
    "if [ -f .chrono-harness/setup-maintenance.sh ]; then sh .chrono-harness/setup-maintenance.sh; fi",
]
"##);
}

#[verifier::external]
// verus-boundary 8549ca983b0334b52a7f1c059fecd8f7b9c7ff564129a000dfbb368907b23022 Writes the generated shell launcher with the selected mode to stdout.
fn emit_host_launcher(mode: &str) {
    print!(r##"#!/bin/sh
# Generated by .chrono-harness/verification/template_setup.rs.
exec /bin/sh "$(/usr/bin/dirname "$0")/verification/launch.sh" template-host {mode}"$0" "$@"
"##);
}

#[verifier::external]
// verus-boundary e5e1b05dbeefbd032786f0a1fb86aa135d7c9a5c467116898a66f872d428200d Reads generated projections and reports the first mismatching byte after same_bytes.
fn compare_projections(stage: &std::path::Path) {
    let projections: [(&str, &[u8]); 3] = [
        ("setup.sh", include_bytes!("../setup.sh")),
        ("template-bootstrap.toml", include_bytes!("../../.config/mise/conf.d/template-bootstrap.toml")),
        ("check-template-host.sh", include_bytes!("../check-template-host.sh")),
    ];
    for (name, checked_in) in projections {
        let expected = std::fs::read(stage.join(name)).expect("read generated projection");
        if !public_case::same_bytes(&expected, checked_in) {
            let offset = expected.iter().zip(checked_in).take_while(|(a, b)| a == b).count();
            eprintln!("{name} differs from its generated projection at byte {offset}");
            std::process::exit(1);
        }
    }
}

#[verifier::external]
// verus-boundary 0e7d10dcb773b47e0ca5789a3e0fc71de478725b1e1ee4bdd40470fdd0e9436f Reads native arguments and dispatches the verified projection or platform entrypoint.
fn main() {
    #[cfg(template_host)]
    std::process::exit(host_io::check());
    #[cfg(template_ci_bootstrap)]
    std::process::exit(ci_bootstrap_io::check());
    #[cfg(not(any(template_host, template_ci_bootstrap)))]
    {
        match projection(&std::env::args().nth(1).unwrap_or_default()) {
            Projection::Compare => {
                let path = std::env::args_os().nth(2).expect("projection directory");
                compare_projections(std::path::Path::new(&path));
            }
            Projection::Mise => emit_mise(),
            Projection::Host => emit_host_launcher(""),
            Projection::Setup => emit_setup(),
        }
    }
}
