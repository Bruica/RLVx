// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
use rlvx::dictionary::{active_entries, firestorm_entries, unique_names, EXPERIMENTAL_NAMES, RLV_ONLY_NAMES};
use rlvx::types::BhvrFlags;
use rlvx::{CmdRet, Engine, FakeHost};
use std::collections::BTreeSet;
use std::fs;

fn fixture_lines() -> Vec<String> {
    fs::read_to_string("tests/fixtures/firestorm_rlva_catalog.txt")
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| line.trim().trim_start_matches('\u{feff}').to_string())
        .collect()
}

#[test]
fn dictionary_matches_frozen_firestorm_fixture() {
    let live: Vec<String> = firestorm_entries()
        .into_iter()
        .map(|entry| {
            let mut flags = Vec::new();
            if entry.flags.contains(BhvrFlags::STRICT) {
                flags.push("strict");
            }
            if entry.flags.contains(BhvrFlags::EXPERIMENTAL) {
                flags.push("experimental");
            }
            if entry.flags.contains(BhvrFlags::SYNONYM) {
                flags.push("synonym");
            }
            if entry.flags.contains(BhvrFlags::DEPRECATED) {
                flags.push("deprecated");
            }
            format!("{} {} {}", entry.name, entry.param_type.as_fixture(), flags.join(","))
                .trim_end()
                .to_string()
        })
        .collect();
    assert_eq!(live, fixture_lines());
    assert_eq!(live.len(), 191);
    assert_eq!(unique_names(&firestorm_entries()).len(), 176);
}

#[test]
fn getcommand_lists_dictionary_and_sec_names() {
    let mut host = FakeHost::fixture();
    let mut engine = Engine::new(true);
    engine.process_owner_say(&mut host, "object-a", "@getcommand=1234");
    let reply = host
        .replies
        .iter()
        .filter(|(channel, _)| *channel == 1234)
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("/");
    let names: Vec<&str> = reply.split('/').collect();
    for entry in firestorm_entries() {
        assert!(names.contains(&entry.name), "missing {}", entry.name);
        if entry.flags.contains(BhvrFlags::STRICT) {
            let sec = format!("{}_sec", entry.name);
            assert!(names.iter().any(|n| *n == sec), "missing {sec}");
        }
    }
    for banned in ["shownametagsself", "json", "setenv_daytime", "setdebug_avatarsex", "setrot", "clear"] {
        assert!(!names.contains(&banned), "{banned} should be absent");
    }
}

#[test]
fn getcommand_filters_and_separators() {
    let mut host = FakeHost::fixture();
    let mut engine = Engine::new(true);
    engine.process_owner_say(&mut host, "object-a", "@getcommand:sit=1234");
    let sit = host.last_reply().unwrap().to_string();
    assert!(sit.split('/').all(|name| name.contains("sit")));

    engine.process_owner_say(&mut host, "object-a", "@getcommand:;force=1234");
    let force = host.last_reply().unwrap().to_string();
    assert!(force.contains("unsit"));
    assert!(!force.split('/').any(|name| name == "jump"));

    engine.process_owner_say(&mut host, "object-a", "@getcommand:;reply=1234");
    assert!(host.last_reply().unwrap().contains("version"));

    engine.process_owner_say(&mut host, "object-a", "@getcommand:;add=1234");
    let add = host
        .replies
        .iter()
        .rev()
        .filter(|(channel, _)| *channel == 1234)
        .map(|(_, text)| text.clone())
        .collect::<Vec<_>>()
        .join("/");
    assert!(add.contains("jump"));

    engine.process_owner_say(&mut host, "object-a", "@getcommand:foo;any;|=1234");
    assert_eq!(host.last_reply().unwrap(), "");
}

#[test]
fn experimental_off_hides_experimental_commands() {
    let engine = Engine::new(false);
    let names = unique_names(engine.entries());
    for name in EXPERIMENTAL_NAMES {
        if *name == "sendchannel_except_sec" {
            continue;
        }
        assert!(!names.iter().any(|n| n == name), "{name} should be absent");
    }
    let mut host = FakeHost::fixture();
    let mut engine = Engine::new(false);
    assert_eq!(
        engine.process_one(&mut host, "object-a", "allowidle=n", true),
        CmdRet::FailedUnknown
    );
}

#[test]
fn unknown_and_classic_rlv_only_names_fail() {
    let mut host = FakeHost::fixture();
    let mut engine = Engine::new(true);
    for command in [
        "shownametagsself=n",
        "shownametagsself=y",
        "json=n",
        "notacommand=n",
        "sit_sec=n",
        "camdrawmin:1.5=n",
        "camdrawmax:3=n",
        "camdrawalphamin:0=n",
        "camdrawalphamax:1=n",
        "camdrawcolor:0;0;0=n",
        "defaultwear=n",
        "denypermission=n",
        "getblacklist=1234",
        "versionnumbl=1234",
        "getcam_zoom=1234",
        "getcam_zoommin=1234",
        "getcam_zoommax=1234",
        "addoutfitoverorreplace:Outfit=force",
        "addoutfitalloverorreplace:Outfit=force",
        "addoutfitthisoverorreplace:Cuffs=force",
        "addoutfitallthisoverorreplace:Cuffs=force",
    ] {
        let ret = engine.process_one(&mut host, "object-a", command, true);
        assert_eq!(ret, CmdRet::FailedUnknown, "{command}");
    }
    for name in RLV_ONLY_NAMES {
        assert!(!unique_names(&active_entries(true)).iter().any(|n| n == name));
    }
}

#[test]
fn docs_cover_implemented_and_rlv_only_names() {
    let commands = fs::read_to_string("../../docs/commands.md").unwrap();
    let rlv_only = fs::read_to_string("../../docs/rlv-only.md").unwrap();
    let mut needed = BTreeSet::new();
    for entry in firestorm_entries() {
        needed.insert(entry.name.to_string());
        if entry.flags.contains(BhvrFlags::STRICT) {
            needed.insert(format!("{}_sec", entry.name));
        }
    }
    for extra in [
        "clear",
        "setrot",
        "setoverlay_alpha",
        "setoverlay_texture",
        "setoverlay_tint",
        "setsphere_mode",
        "setenv_daytime",
        "getenv_daytime",
        "setdebug_avatarsex",
        "getdebug_avatarsex",
    ] {
        needed.insert(extra.to_string());
    }
    for name in needed {
        assert!(
            commands.contains(&format!("## `{name}`")) || commands.contains(&format!("## {name}")),
            "docs/commands.md missing {name}"
        );
    }
    for name in RLV_ONLY_NAMES {
        assert!(rlv_only.contains(name), "docs/rlv-only.md missing {name}");
    }
}
