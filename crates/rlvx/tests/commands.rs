// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
use rlvx::dictionary::firestorm_entries;
use rlvx::types::ParamType;
use rlvx::{CmdRet, Engine, FakeHost, Host, ImQueryConsent};

fn setup() -> (Engine, FakeHost) {
    (Engine::new(true), FakeHost::fixture())
}

#[test]
fn parser_and_intake_cases() {
    let (mut engine, mut host) = setup();
    assert_eq!(engine.process_one(&mut host, "object-a", "sit=n", true), CmdRet::Success);
    assert!(!engine.can_sit());
    assert_eq!(engine.process_one(&mut host, "object-a", "sit=y", true), CmdRet::Success);
    assert!(engine.can_sit());
    assert_eq!(engine.process_one(&mut host, "object-a", "SIT=N", true), CmdRet::Success);
    assert_eq!(engine.process_one(&mut host, "object-a", "sit", true), CmdRet::FailedSyntax);
    assert_eq!(engine.process_one(&mut host, "object-a", "=n", true), CmdRet::FailedSyntax);
    assert_eq!(engine.process_one(&mut host, "object-a", "sit=", true), CmdRet::FailedSyntax);
    assert!(engine.process_owner_say(&mut host, "object-a", "sit=n").is_empty());
    let results = engine.process_owner_say(&mut host, "object-a", "@unsit=force,fly=n");
    assert_eq!(results.len(), 2);
}

#[test]
fn version_and_reply_channel_rules() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@version=1234");
    assert_eq!(host.last_reply().unwrap(), "RestrainedLife viewer v3.4.3 (RLVa 2.4.2)");
    engine.process_owner_say(&mut host, "object-a", "@versionnew=1234");
    assert_eq!(host.last_reply().unwrap(), "RestrainedLove viewer v3.4.3 (RLVa 2.4.2)");
    engine.process_owner_say(&mut host, "object-a", "@versionnum=1234");
    assert_eq!(host.last_reply().unwrap(), "3040300");
    engine.process_owner_say(&mut host, "object-a", "@versionnum:impl=1234");
    assert_eq!(host.last_reply().unwrap(), "2040213");
    engine.process_owner_say(&mut host, "object-a", "@version:foo=1234");
    assert_eq!(host.last_reply().unwrap(), "RestrainedLife viewer v3.4.3 (RLVa 2.4.2)");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "version=0", true),
        CmdRet::FailedParam
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "version=-1234", true),
        CmdRet::FailedParam
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "version=2147483647", true),
        CmdRet::FailedParam
    );
    assert_eq!(
        engine.process_one(&mut host, "console", "version=0", true),
        CmdRet::Success
    );
}

#[test]
fn restriction_state_clear_and_status() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@sit=n");
    engine.process_owner_say(&mut host, "object-a", "@getstatus=10");
    assert_eq!(host.last_reply().unwrap(), "/sit");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sit=n", true),
        CmdRet::SuccessDuplicate
    );
    engine.process_owner_say(&mut host, "object-b", "@sit=n");
    engine.process_owner_say(&mut host, "object-a", "@sit=y");
    assert!(!engine.can_sit());
    engine.process_owner_say(&mut host, "object-b", "@fly=n");
    engine.process_owner_say(&mut host, "object-b", "@clear=sit");
    assert!(engine.can_sit());
    assert!(!engine.can_fly());
    engine.process_owner_say(&mut host, "object-b", "@clear");
    assert!(engine.can_sit());
    assert!(engine.can_fly());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "fly=y", true),
        CmdRet::SuccessUnset
    );
    engine.process_owner_say(&mut host, "object-a", "@setcam=n");
    assert_eq!(
        engine.process_one(&mut host, "object-b", "setcam=n", true),
        CmdRet::FailedLock
    );
}

#[test]
fn query_replies_and_empty_failures() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@getattach:chest=1234");
    assert_eq!(host.last_reply().unwrap(), "1");
    engine.process_owner_say(&mut host, "object-a", "@getattach:nope=1234");
    assert_eq!(host.last_reply().unwrap(), "");
    engine.process_owner_say(&mut host, "object-a", "@getoutfit:shirt=1234");
    assert_eq!(host.last_reply().unwrap(), "1");
    engine.process_owner_say(&mut host, "object-a", "@getinv=1234");
    assert!(host.last_reply().unwrap().contains("Outfit"));
    assert!(!host.last_reply().unwrap().contains(".secret"));
    engine.process_owner_say(&mut host, "object-a", "@getheightoffset=1234");
    assert_eq!(host.last_reply().unwrap(), "0.00");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "getheightoffset:1=1234", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@getsitid=1234");
    assert_eq!(
        host.last_reply().unwrap(),
        "00000000-0000-0000-0000-000000000000"
    );
    engine.process_owner_say(&mut host, "object-a", "@getgroup=1234");
    assert_eq!(host.last_reply().unwrap(), "none");
    engine.process_owner_say(&mut host, "object-a", "@findfolder:Cuffs=1234");
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    engine.process_owner_say(&mut host, "object-a", "@getpath:shirt=1234");
    assert_eq!(host.last_reply().unwrap(), "Outfit");
    engine.process_owner_say(&mut host, "object-a", "@getpath:chest=1234");
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    engine.process_owner_say(&mut host, "object-a", "@getpath=1234");
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    engine.process_owner_say(&mut host, "object-a", "@getpathnew:chest=1234");
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    assert_eq!(
        engine.process_one(
            &mut host,
            "object-a",
            "getpath:22222222-2222-2222-2222-222222222222=1234",
            true
        ),
        CmdRet::FailedOption
    );
    host.worn[1].object_id = Some("cccccccc-cccc-cccc-cccc-cccccccccccc".into());
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@getpath:cccccccc-cccc-cccc-cccc-cccccccccccc=1234",
    );
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    host.worn[1].object_id = Some("object-a".into());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "getpath:not-a-path=1234", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@getcam_fov=1234");
    assert_eq!(host.last_reply().unwrap(), "1.047");
}

#[test]
fn nametag_and_restriction_queries() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@shownametags=n,@jump=n,@acceptpermission=n");
    assert!(!engine.can_jump());
    assert!(!engine.can_accept_permission());
    assert!(engine.can_show_name_tag(host.agent_id(), host.agent_id(), 0.0));
    assert!(!engine.can_show_name_tag(
        "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
        host.agent_id(),
        4.0
    ));
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@recvchat:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
    );
    engine.process_owner_say(&mut host, "object-a", "@recvchat_sec=n");
    assert!(!engine.can_recv_chat("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    assert!(engine.can_recv_chat("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"));
    engine.process_owner_say(&mut host, "object-a", "@recvchat_sec=y");
    assert!(engine.can_recv_chat("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(&mut host, "object-a", "@chatnormal=n");
    assert_eq!(engine.chat_volume(rlvx::types::ChatVolume::Normal), rlvx::types::ChatVolume::Whisper);
    engine.process_owner_say(&mut host, "object-a", "@sendchannel:0=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sendchannel:0=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "editobj=n", true),
        CmdRet::FailedOption
    );
}

#[test]
fn force_inventory_camera_env_overlay() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@sit:dddddddd-dddd-dddd-dddd-dddddddddddd=force");
    assert_eq!(host.sitting_on().as_deref(), Some("dddddddd-dddd-dddd-dddd-dddddddddddd"));
    engine.process_owner_say(&mut host, "object-a", "@unsit=force");
    assert!(host.sitting_on().is_none());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sit:not-a-uuid=force", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@fly=force");
    assert!(host.is_flying());
    engine.process_owner_say(&mut host, "object-a", "@fly:false=force");
    assert!(!host.is_flying());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "fly:start=force", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@attach:Outfit=force");
    engine.process_owner_say(&mut host, "object-a", "@addoutfit:Outfit=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attach:Missing=force", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@adjustheight:-5=force");
    engine.process_owner_say(&mut host, "object-a", "@tpto:128/128/25=force");
    engine.process_owner_say(&mut host, "object-a", "@setgroup:Test Group=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setgroup:Test Group=force", true),
        CmdRet::FailedThrottled
    );
    engine.process_owner_say(&mut host, "object-a", "@setrot:1.57=force");
    engine.process_owner_say(&mut host, "object-a", "@setcam_avdist:1.5=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setcam_avdist=n", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@camavdist:1.5=n");
    engine.process_owner_say(&mut host, "object-a", "@setoverlay=n,@setoverlay_alpha:0.8=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setoverlay_texture:not-a-uuid=force", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-b", "setsphere_mode:1=force", true),
        CmdRet::FailedUnheldBehaviour
    );
    engine.process_owner_say(&mut host, "object-a", "@setsphere=n,@setsphere_mode:1=force");
    engine.process_owner_say(&mut host, "object-a", "@setenv_daytime:0.5=force,@getenv_daytime=1234");
    assert_eq!(host.last_reply().unwrap(), "0.5");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setenv_daytime:2=force", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setcam_avdist=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setcam_avdist:abc=n", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@setcam_avdist:1.5=n");
    engine.process_owner_say(&mut host, "object-b", "@setcam_avdist:3.0=n");
    assert_eq!(engine.combined_modifier("setcam_avdist"), Some(3.0));
    engine.process_owner_say(&mut host, "object-a", "@camavdist:1.5=n");
    engine.process_owner_say(&mut host, "object-a", "@getstatus=1234");
    assert!(host.last_reply().unwrap().contains("camavdist:1.5"));
    engine.process_owner_say(&mut host, "object-a", "@getdebug_avatarsex=1234");
    engine.process_owner_say(&mut host, "object-a", "@setdebug_avatarsex:1=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setdebug_aspectratio:1=force", true),
        CmdRet::FailedDisabled
    );
    engine.process_owner_say(&mut host, "object-a", "@notify:2222=add,@detach=n");
    assert!(host.notifies.iter().any(|(_, text)| text == "/detach=n"));
}

#[test]
fn every_dictionary_entry_has_an_accepted_sample() {
    let (mut engine, mut host) = setup();
    for entry in firestorm_entries() {
        engine.process_owner_say(&mut host, "object-a", "@clear");
        if entry.name == "setoverlay_tween" {
            engine.process_owner_say(&mut host, "object-a", "@setoverlay=n");
        }
        let sample = sample_for(entry.name, entry.param_type, entry.option);
        let ret = engine.process_one(&mut host, "object-a", &sample, true);
        assert!(
            ret.is_success() || ret == CmdRet::FailedLock || ret == CmdRet::Success,
            "{} sample {sample} -> {ret:?}",
            entry.name
        );
        if entry.flags_strict() {
            let sec = sample.replacen(entry.name, &format!("{}_sec", entry.name), 1);
            let _ = engine.process_one(&mut host, "object-a", &sec, true);
        }
    }
}

trait StrictFlag {
    fn flags_strict(&self) -> bool;
}
impl StrictFlag for rlvx::dictionary::DictEntry {
    fn flags_strict(&self) -> bool {
        self.flags.contains(rlvx::types::BhvrFlags::STRICT)
    }
}

fn sample_for(name: &str, param_type: ParamType, option: rlvx::types::OptionKind) -> String {
    match param_type {
        ParamType::Reply => match name {
            "findfolder" | "findfolders" => format!("{name}:Cuffs=1234"),
            "getpath" | "getpathnew" => format!("{name}:shirt=1234"),
            _ => format!("{name}=1234"),
        },
        ParamType::Force => match name {
            "fly" => "fly=force".into(),
            "unsit" | "sitground" | "detachme" => format!("{name}=force"),
            "sit" => "sit:dddddddd-dddd-dddd-dddd-dddddddddddd=force".into(),
            "tpto" => "tpto:128/128/25=force".into(),
            "adjustheight" => "adjustheight:-5=force".into(),
            "setgroup" => "setgroup:none=force".into(),
            "setcam_mode" => "setcam_mode:reset=force".into(),
            "setcam_fov" => "setcam_fov:1.047=force".into(),
            "setoverlay_tween" => "setoverlay_tween:0;;1=force".into(),
            "setcam_eyeoffset" | "setcam_focusoffset" => format!("{name}:<0,0,0>=force"),
            "setcam_eyeoffsetscale" => "setcam_eyeoffsetscale:1=force".into(),
            "setcam_focus" => "setcam_focus:dddddddd-dddd-dddd-dddd-dddddddddddd=force".into(),
            "detach" | "remattach" => format!("{name}:chest=force"),
            "remoutfit" => "remoutfit:shirt=force".into(),
            _ => format!("{name}:Outfit=force"),
        },
        _ => match option {
            rlvx::types::OptionKind::None => format!("{name}=n"),
            rlvx::types::OptionKind::Exception => {
                if name.starts_with("sendchannel") {
                    format!("{name}:5=n")
                } else {
                    format!("{name}:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n")
                }
            }
            rlvx::types::OptionKind::Folder => format!("{name}:Cuffs=n"),
            rlvx::types::OptionKind::Modifier => format!("{name}:1.5=n"),
            rlvx::types::OptionKind::Channel | rlvx::types::OptionKind::Notify => {
                format!("{name}:2222=n")
            }
            _ => format!("{name}=n"),
        },
    }
}

#[test]
fn retained_blocked_and_im_queries() {
    let (mut engine, mut host) = setup();
    host.ready = false;
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sit=n", true),
        CmdRet::Retained
    );
    host.ready = true;
    engine.process_retained(&mut host);
    assert!(!engine.can_sit());
    engine.block_object("object-b");
    assert_eq!(
        engine.process_one(&mut host, "object-b", "fly=n", true),
        CmdRet::FailedBlocked
    );
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@version"));
    assert!(host.busy_ims.iter().any(|(_, text)| text.contains("RestrainedLove")));
    assert!(host.ims.is_empty());
}

#[test]
fn plan_edge_cases() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@getcommand:shownametagsself=1234");
    assert_eq!(host.last_reply().unwrap(), "");
    host.has_shared_root = false;
    engine.process_owner_say(&mut host, "object-a", "@getinv=1234");
    assert_eq!(host.last_reply().unwrap(), "");
    host.has_shared_root = true;
    host.compat.insert("object-a".into());
    engine.process_owner_say(&mut host, "object-a", "@version=1234");
    assert!(host.last_reply().unwrap().contains("2.9.28"));
    host.compat.clear();
    engine.process_owner_say(&mut host, "object-b", "@unsit=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "unsit=force", true),
        CmdRet::FailedLock
    );
    engine.process_owner_say(&mut host, "object-b", "@fly=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "fly=force", true),
        CmdRet::FailedLock
    );
    engine.process_owner_say(&mut host, "object-a", "@setoverlay=n");
    assert!(host.overlays.contains_key("object-a"));
    engine.process_owner_say(&mut host, "object-a", "@setoverlay_alpha:0.8=force");
    engine.process_owner_say(&mut host, "object-a", "@setoverlay_alpha=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "tpto=force", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@setgroup:Test Group=force");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "setgroup:none=force", true),
        CmdRet::FailedThrottled
    );
    engine.process_owner_say(&mut host, "object-a", "@clear");
    for command in [
        "clear",
        "setrot:1.57=force",
        "setoverlay=n",
        "setoverlay_alpha:0.5=force",
        "setoverlay_texture:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=force",
        "setoverlay_tint:<1,0,0>=force",
        "setsphere=n",
        "setsphere_mode:1=force",
        "setsphere_origin:0=force",
        "setsphere_color:<0,0,0>=force",
        "setsphere_distmin:2=force",
        "setsphere_distmax:8=force",
        "setsphere_distextend:1=force",
        "setsphere_param:<0,0,0,0>=force",
        "setsphere_tween:1=force",
        "setsphere_valuemin:0=force",
        "setsphere_valuemax:1=force",
        "setdebug_avatarsex:1=force",
        "getdebug_avatarsex=1234",
        "setenv_daytime:0.5=force",
        "getenv_daytime=1234",
        "setenv_cloud:0.2=force",
        "getenv_sunmooncolor=1234",
    ] {
        let ret = engine.process_one(&mut host, "object-a", command, true);
        assert!(ret.is_success(), "{command} -> {ret:?}");
    }
    for sec in [
        "accepttp_sec=n",
        "accepttprequest_sec=n",
        "recvchat_sec=n",
        "recvchatfrom_sec:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
        "recvemote_sec=n",
        "recvemotefrom_sec:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
        "recvim_sec=n",
        "recvimfrom_sec:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
        "sendchannel_sec=n",
        "sendchannel_except_sec:5=n",
        "sendim_sec=n",
        "sendimto_sec:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
        "share_sec=n",
        "shownames_sec=n",
        "shownametags_sec=n",
        "startim_sec=n",
        "startimto_sec:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
        "tplure_sec=n",
        "tprequest_sec=n",
    ] {
        let ret = engine.process_one(&mut host, "object-a", sec, true);
        assert!(ret.is_success() || ret == CmdRet::SuccessDuplicate, "{sec} -> {ret:?}");
        let unlock = sec.replacen("=n", "=y", 1);
        let _ = engine.process_one(&mut host, "object-a", &unlock, true);
    }
}

#[test]
fn viewer_query_and_lock_surface() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@sit=n,@unsit=n,@showloc=n,@share=n");
    assert!(!engine.can_sit_now(&host));
    assert!(engine.can_stand(&host));
    assert!(!engine.can_show_location());
    assert!(!engine.can_give_inventory("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@share:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb=n",
    );
    assert!(engine.can_give_inventory("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));

    engine.process_owner_say(&mut host, "object-a", "@clear");
    engine.process_owner_say(&mut host, "object-a", "@recvchat=n");
    engine.process_owner_say(
        &mut host,
        "object-b",
        "@recvchat:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
    );
    assert!(engine.can_recv_chat("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"));
    assert!(!engine.can_recv_chat("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(&mut host, "object-a", "@recvchat_sec=n");
    assert!(!engine.can_recv_chat("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"));
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@recvchat:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
    );
    assert!(engine.can_recv_chat("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"));
    engine.process_owner_say(&mut host, "object-a", "@clear");
    engine.process_owner_say(&mut host, "object-b", "@clear");
    engine.process_owner_say(&mut host, "object-a", "@recvchat=n,@permissive=n");
    engine.process_owner_say(
        &mut host,
        "object-b",
        "@recvchat:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=n",
    );
    assert!(!engine.can_recv_chat("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"));

    engine.process_owner_say(&mut host, "object-a", "@clear");
    engine.process_owner_say(&mut host, "object-b", "@clear");
    engine.process_owner_say(&mut host, "object-a", "@addattach:chest=n,@remoutfit:shirt=n");
    assert!(!engine.can_wear_item("Cuffs", None, Some("chest"), true));
    assert!(!engine.can_unwear_item("Outfit", Some("shirt"), None, true, false));
    assert_eq!(
        engine.process_one(&mut host, "object-a", "remoutfit:shirt=force", true),
        CmdRet::Success
    );
    assert!(host.worn_layer("shirt"));
    engine.process_owner_say(&mut host, "object-a", "@addattach:chest=y,@remoutfit:shirt=y");
    assert!(engine.can_wear_item("Cuffs", None, Some("chest"), true));

    engine.process_owner_say(&mut host, "object-a", "@recvim:10;20=n");
    assert!(!engine.can_recv_im(&host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(&mut host, "object-a", "@redirchat:2222=n");
    assert_eq!(engine.redir_chat_channel(), Some(2222));
    engine.process_owner_say(&mut host, "object-a", "@getattachnames=1234");
    assert!(host.last_reply().unwrap().contains("chest"));

    engine.process_owner_say(&mut host, "object-a", "@unsharedwear=n");
    assert!(!engine.can_wear_item("Objects", None, None, false));
    assert!(engine.can_wear_item("Cuffs", None, Some("chest"), true));
    engine.process_owner_say(&mut host, "object-a", "@detach=n");
    engine.on_attach(&mut host, "object-a");
    assert!(!engine.can_detach_object(&host, "object-a", Some("chest")));

    let mut settings = engine.settings().clone();
    settings.enabled = false;
    engine.set_settings(settings);
    assert_eq!(
        engine.process_one(&mut host, "object-a", "fly=n", true),
        CmdRet::FailedDisabled
    );
}

#[test]
fn missing_shared_folder_is_rejected() {
    let (mut engine, mut host) = setup();
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attachthis:Missing=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "detachthis:Missing=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attach:Missing=force", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "detach:Missing=force", true),
        CmdRet::FailedOption
    );
    host.has_shared_root = false;
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attachthis:Cuffs=n", true),
        CmdRet::FailedNoSharedRoot
    );
}

#[test]
fn unused_settings_change_query_results() {
    let (mut engine, mut host) = setup();
    assert!(engine.can_accept_shared_offer(&host));
    let mut settings = engine.settings().clone();
    settings.forbid_give_to_rlv = true;
    engine.set_settings(settings);
    assert!(!engine.can_accept_shared_offer(&host));

    assert!(!engine.hide_locked_inventory());
    let mut settings = engine.settings().clone();
    settings.hide_locked_inventory = true;
    engine.set_settings(settings);
    assert!(engine.hide_locked_inventory());

    assert!(engine.can_replace_item(&host, "Outfit", Some("shirt"), None, true));
    engine.process_owner_say(&mut host, "object-a", "@remoutfit:shirt=n");
    assert!(!engine.can_replace_item(&host, "Outfit", Some("shirt"), None, true));
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attach:Outfit=force", true),
        CmdRet::Success
    );
    assert!(host.worn_layer("shirt"));

    engine.process_owner_say(
        &mut host,
        "object-a",
        "@touchthis:dddddddd-dddd-dddd-dddd-dddddddddddd=n",
    );
    assert!(!engine.touch_this_ignores_click(&host, "dddddddd-dddd-dddd-dddd-dddddddddddd"));
    let mut settings = engine.settings().clone();
    settings.touch_this_ignore_clicks = true;
    engine.set_settings(settings);
    assert!(engine.touch_this_ignores_click(&host, "dddddddd-dddd-dddd-dddd-dddddddddddd"));
    assert!(!engine.can_touch(&host, "dddddddd-dddd-dddd-dddd-dddddddddddd"));
}

#[test]
fn im_list_can_wait_for_consent() {
    let (mut engine, mut host) = setup();
    host.im_consent = ImQueryConsent::Pending;
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@list"));
    assert!(host.ims.is_empty());
    assert_eq!(
        engine.pending_im_queries(),
        &[(
            "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb".into(),
            "@list".into()
        )]
    );
    assert!(engine.answer_im_query(
        &mut host,
        "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
        "@list",
        true
    ));
    assert!(host.ims.iter().any(|(_, text)| !text.contains("denied")));
    host.ims.clear();
    host.im_consent = ImQueryConsent::Pending;
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@except"));
    assert!(engine.answer_im_query(
        &mut host,
        "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
        "@except",
        false
    ));
    assert_eq!(
        host.busy_ims.last().unwrap().1,
        rlvx::IM_LIST_DENY
    );
    assert!(host.ims.is_empty());
}

#[test]
fn force_wear_flushes_before_lock_and_can_delay() {
    let (mut engine, mut host) = setup();
    host.queue_wear = true;
    engine.process_owner_say(&mut host, "object-a", "@attach:Cuffs=force");
    assert!(!host.pending_wear.is_empty());
    engine.process_owner_say(&mut host, "object-a", "@addattach:chest=n");
    assert!(host.pending_wear.is_empty());
    assert!(host
        .actions
        .iter()
        .any(|action| action.to_ascii_lowercase().starts_with("wear:cuffs")
            || action.starts_with("wear-item:")));

    let (mut engine, mut host) = setup();
    host.inventory_ready = false;
    host.object_folders.remove("object-a");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "attachthis:Outfit=force", true),
        CmdRet::SuccessDelayed
    );
    host.inventory_ready = true;
    host.object_folders
        .insert("object-a".into(), "Cuffs".into());
    engine.process_retained(&mut host);
    assert!(host
        .actions
        .iter()
        .any(|action| action.starts_with("wear:") || action.starts_with("wear-item:")));
}

#[test]
fn touch_and_sit_use_click_offset() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@fartouch=n");
    assert!(engine.can_touch(&host, "object-b"));
    assert!(!engine.can_touch_at(&host, "object-b", [1.0, 0.0, 0.0]));
    assert!(engine.can_interact(&host, "object-b"));
    assert!(!engine.can_interact_at(&host, "object-b", [1.0, 0.0, 0.0]));
    engine.process_owner_say(&mut host, "object-a", "@sittp=n");
    assert!(engine.can_sit_object(&host, Some("object-b")));
    assert!(!engine.can_sit_object_at(&host, Some("object-b"), [1.0, 0.0, 0.0]));
}

#[test]
fn temp_attach_and_experience_block() {
    let (mut engine, mut host) = setup();
    host.temp_attachments.insert("object-a".into());
    let mut settings = engine.settings().clone();
    settings.enable_temp_attach = false;
    engine.set_settings(settings);
    assert!(engine
        .process_owner_say(&mut host, "object-a", "@sit=n")
        .is_empty());
    assert!(engine.can_sit());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sit=n", true),
        CmdRet::FailedDisabled
    );

    let (mut engine, mut host) = setup();
    assert!(engine.is_allowed_experience("exp-ok", rlvx::types::SIM_ACCESS_MATURE));
    assert!(!engine.is_allowed_experience("exp-ok", rlvx::types::SIM_ACCESS_PG));
    let mut settings = engine.settings().clone();
    settings.experience_maturity_threshold = 0;
    engine.set_settings(settings);
    assert!(!engine.is_allowed_experience("exp-ok", rlvx::types::SIM_ACCESS_ADULT));
    let mut settings = engine.settings().clone();
    settings.experience_maturity_threshold = 2;
    settings.blocked_experiences = vec!["exp-bad".into()];
    engine.set_settings(settings);
    assert!(!engine.is_allowed_experience("exp-bad", rlvx::types::SIM_ACCESS_ADULT));

    host.objects.insert("temp-exp".into());
    host.object_names
        .insert("temp-exp".into(), "Blocked Toy".into());
    host.temp_attachments.insert("temp-exp".into());
    engine.on_experience_attach(&host, "exp-bad", rlvx::types::SIM_ACCESS_ADULT, "Blocked Toy");
    assert!(engine.has_unresolved_blocked_object(&host));
    assert_eq!(
        engine.process_one(&mut host, "temp-exp", "sit=n", true),
        CmdRet::Success
    );
    engine.process_owner_say(&mut host, "temp-exp", "@fly=n");
    assert!(!engine.can_fly());
    engine.on_attach(&mut host, "temp-exp");
    assert!(engine.can_sit());
    assert!(engine.can_fly());
    assert!(!engine.has_unresolved_blocked_object(&host));
    assert_eq!(
        engine.process_one(&mut host, "temp-exp", "jump=n", true),
        CmdRet::FailedBlocked
    );
    engine.clear_issuer("temp-exp");
    assert_eq!(
        engine.process_one(&mut host, "temp-exp", "jump=n", true),
        CmdRet::Success
    );

    let (mut engine, mut host) = setup();
    engine.on_experience_attach(
        &host,
        rlvx::DEFAULT_BLOCKED_EXPERIENCE,
        rlvx::types::SIM_ACCESS_ADULT,
        "Default Block",
    );
    assert!(engine.has_unresolved_blocked_object(&host));
    host.now = 299.0;
    engine.on_gc(&mut host);
    assert!(engine.has_unresolved_blocked_object(&host));
    host.now = 300.0;
    engine.on_gc(&mut host);
    assert!(!engine.has_unresolved_blocked_object(&host));
    assert!(!engine.is_allowed_experience(
        rlvx::DEFAULT_BLOCKED_EXPERIENCE,
        rlvx::types::SIM_ACCESS_ADULT
    ));
}

#[test]
fn im_strings_list_dump_and_reply_truncation() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@sit=n,@recvchat:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb=n",
    );
    engine.process_owner_say(&mut host, "object-b", "@fly=n");
    host.ims.clear();
    host.busy_ims.clear();
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@list"));
    assert!(host.busy_ims.is_empty());
    let list = host
        .ims
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(list.contains("RestrainedLove viewer v3.4.3 (RLVa 2.4.2)"));
    assert!(list.contains("Cuff Object:"));
    assert!(list.contains(" -> sit"));
    assert!(!list.contains("recvchat:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    assert!(list.contains(rlvx::IM_LIST_SUFFIX));
    let cuff_at = list.find("Cuff Object:").unwrap();
    let world_at = list.find("World Object:").unwrap();
    assert!(cuff_at < world_at);

    host.ims.clear();
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@except"));
    let except = host
        .ims
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(except.contains(" -> recvchat:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    assert!(!except.contains(" -> sit"));
    assert!(!except.contains(rlvx::IM_LIST_SUFFIX));

    host.im_consent = ImQueryConsent::Deny;
    host.ims.clear();
    host.busy_ims.clear();
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@list"));
    assert_eq!(host.busy_ims.last().unwrap().1, rlvx::IM_LIST_DENY);
    assert!(host.ims.is_empty());

    host.busy_ims.clear();
    engine.process_owner_say(&mut host, "object-a", "@startim=n");
    host.open_sessions
        .insert("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb".into());
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@stopim"));
    assert_eq!(host.busy_ims.last().unwrap().1, rlvx::IM_STOP_ENDSESSION);
    assert!(host
        .actions
        .iter()
        .any(|action| action == "endim:bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    assert!(!host.has_open_session("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(&mut host, "object-a", "@startim=y");
    host.busy_ims.clear();
    assert!(engine.process_im_query(&mut host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "@stopim"));
    assert_eq!(host.busy_ims.last().unwrap().1, rlvx::IM_STOP_NOSESSION);

    engine.process_owner_say(&mut host, "object-a", "@getcommand=1234");
    let truncated = host.last_reply().unwrap();
    assert!(truncated.len() <= 1023);
    assert!(!truncated.contains("startim_sec"));
    engine.process_owner_say(&mut host, "console", "@getcommand=0");
    assert!(host.last_reply().unwrap().contains("startim_sec"));
}

#[test]
fn filter_chat_matches_firestorm_rules() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(&mut host, "object-a", "@sendchat=n,@redirchat:2222=n");
    assert_eq!(engine.filter_chat("hello", true), ("...".into(), true));
    assert_eq!(engine.filter_chat("((ooc))", true), ("((ooc))".into(), false));
    assert_eq!(engine.filter_chat("/short", true), ("/short".into(), false));
    assert_eq!(engine.filter_chat("/toolong", true), ("...".into(), true));
    assert_eq!(
        engine.filter_chat("/me waves?", true),
        ("...".into(), true)
    );
    assert_eq!(
        engine.filter_chat("/me waves at everyone here", true),
        ("/me waves at everyon".into(), false)
    );
    engine.process_owner_say(&mut host, "object-a", "@emote=n");
    assert_eq!(
        engine.filter_chat("/me waves at everyone here", true),
        ("/me waves at everyone here".into(), false)
    );
    assert!(engine.should_redir_chat("hello"));
    assert!(!engine.should_redir_chat("((ooc))"));
    assert!(!engine.should_redir_chat("/me waves"));

    let mut settings = engine.settings().clone();
    settings.show_ellipsis = false;
    engine.set_settings(settings);
    assert_eq!(engine.filter_chat("hello", true), (String::new(), true));
    let mut settings = engine.settings().clone();
    settings.can_ooc = false;
    engine.set_settings(settings);
    assert_eq!(engine.filter_chat("((ooc))", true), (String::new(), true));
}

#[test]
fn pending_ground_sit_nostrip_detach_and_getsitid_root() {
    let (mut engine, mut host) = setup();
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@sit:dddddddd-dddd-dddd-dddd-dddddddddddd=force",
    );
    engine.process_owner_say(&mut host, "object-a", "@sitground=force");
    assert!(host.sitting_on().is_none());
    assert!(!host.sitting_ground);
    assert!(host.actions.iter().any(|action| action == "unsit"));
    engine.on_stand(&mut host);
    assert!(host.sitting_ground);
    engine.process_owner_say(&mut host, "object-a", "@getsitid=1234");
    assert_eq!(host.last_reply().unwrap(), host.agent_id());

    host.unsit();
    host.seat_roots.insert(
        "eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee".into(),
        "dddddddd-dddd-dddd-dddd-dddddddddddd".into(),
    );
    host.objects
        .insert("eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee".into());
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@sit:eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee=force",
    );
    engine.process_owner_say(&mut host, "object-a", "@getsitid=1234");
    assert_eq!(
        host.last_reply().unwrap(),
        "dddddddd-dddd-dddd-dddd-dddddddddddd"
    );

    assert_eq!(
        engine.process_one(
            &mut host,
            "object-a",
            "sit:ffffffff-ffff-ffff-ffff-ffffffffffff=force",
            true
        ),
        CmdRet::FailedOption
    );

    host.worn.push(rlvx::WornItem {
        id: "33333333-3333-3333-3333-333333333333".into(),
        name: "Loose Chest".into(),
        folder: "Cuffs".into(),
        point: Some("chest".into()),
        layer: None,
        nostrip: false,
        shared: true,
        object_id: None,
        gesture: false,
    });
    host.worn.push(rlvx::WornItem {
        id: "44444444-4444-4444-4444-444444444444".into(),
        name: "Keyed Chest".into(),
        folder: "Cuffs".into(),
        point: Some("chest".into()),
        layer: None,
        nostrip: false,
        shared: true,
        object_id: Some("object-c".into()),
        gesture: false,
    });
    engine.process_owner_say(&mut host, "object-a", "@detach:chest=force");
    assert!(host.worn.iter().any(|item| item.name == "Cuff"));
    assert!(!host.worn.iter().any(|item| item.name == "Loose Chest"));
    assert!(!host.worn.iter().any(|item| item.name == "Keyed Chest"));
    assert!(!host.actions.iter().any(|action| action == "detach:chest"));
    engine.process_owner_say(&mut host, "object-a", "@detachme=force");
    assert!(!host.worn.iter().any(|item| item.name == "Cuff"));
}

#[test]
fn named_movement_and_visibility_queries() {
    let (mut engine, mut host) = setup();
    assert!(engine.can_alwaysrun());
    assert!(engine.can_temprun());
    assert!(engine.can_show_self());
    assert!(engine.can_show_self_head());
    engine.process_owner_say(
        &mut host,
        "object-a",
        "@alwaysrun=n,@temprun=n,@showself=n,@showselfhead=n",
    );
    assert!(!engine.can_alwaysrun());
    assert!(!engine.can_temprun());
    assert!(!engine.can_show_self());
    assert!(!engine.can_show_self_head());
}

#[test]
fn firestorm_parity_intake_force_and_queries() {
    let (mut engine, mut host) = setup();
    assert!(engine
        .process_owner_say(&mut host, "object-a", " @sit=n")
        .is_empty());
    assert!(engine.can_sit());
    assert!(engine
        .process_owner_say(&mut host, "object-a", "@a=n")
        .iter()
        .all(|ret| *ret == CmdRet::FailedParam));

    engine.process_owner_say(&mut host, "object-a", "@sit=n,@fly=n");
    engine.process_owner_say(&mut host, "object-a", "@clear=sit");
    assert!(engine.can_sit());
    assert!(!engine.can_fly());
    assert_eq!(
        engine.process_one(&mut host, "object-a", "clear:sit", true),
        CmdRet::FailedSyntax
    );

    engine.process_owner_say(&mut host, "console", "@getcommand=0");
    assert!(host.last_reply().unwrap().contains(';'));
    assert!(!host.last_reply().unwrap().contains('/'));

    engine.process_owner_say(&mut host, "object-a", "@unsit=n");
    assert!(engine.can_accept_tp_offer(&host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    host.sit("dddddddd-dddd-dddd-dddd-dddddddddddd");
    assert!(!engine.can_accept_tp_offer(&host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    host.unsit();

    engine.process_owner_say(&mut host, "object-a", "@sit=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "sitground=force", true),
        CmdRet::Success
    );
    host.unsit();
    engine.process_owner_say(&mut host, "object-a", "@unsit=y");
    engine.process_owner_say(&mut host, "object-b", "@tploc=n");
    assert_eq!(
        engine.process_one(&mut host, "object-b", "tpto:128/128/25=force", true),
        CmdRet::Success
    );

    engine.process_owner_say(&mut host, "object-a", "@redirchat:2222=n,@redirchat:3333=n");
    assert_eq!(engine.redir_chat_channels(), vec![2222, 3333]);

    engine.process_owner_say(&mut host, "object-a", "@showloc=n");
    assert!(!engine.can_highlight_transparent());
    engine.process_owner_say(&mut host, "object-a", "@showloc=y");
    engine.process_owner_say(&mut host, "object-a", "@edit=n");
    assert!(!engine.can_highlight_transparent());

    engine.process_owner_say(&mut host, "object-a", "@getinvworn=1234");
    let worn = host.last_reply().unwrap().to_string();
    assert!(worn.starts_with('|'));
    assert!(worn.contains(",Outfit|"));
    assert!(!worn.contains("|Outfit,"));
    assert!(!worn.contains(".secret"));

    assert_eq!(
        engine.process_one(&mut host, "object-a", "findfolder=1234", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "detach=force", true),
        CmdRet::Success
    );

    engine.process_owner_say(&mut host, "object-a", "@adjustheight:500=force");
    assert_eq!(host.hover_m, 3.0);

    engine.process_owner_say(&mut host, "object-a", "@notify:2222=n");
    engine.notify_sit(&mut host, None, true);
    engine.notify_sit(
        &mut host,
        Some("dddddddd-dddd-dddd-dddd-dddddddddddd"),
        true,
    );
    engine.notify_reattach(&mut host, "chest", true);
    assert!(host
        .notifies
        .iter()
        .any(|(_, text)| text == "/sat ground legally"));
    assert!(host.notifies.iter().any(|(_, text)| {
        text == "/sat object legally dddddddd-dddd-dddd-dddd-dddddddddddd"
    }));
    assert!(host
        .notifies
        .iter()
        .any(|(_, text)| text == "/reattached legally chest"));

    host.objects.remove("object-b");
    engine.on_gc(&mut host);
    assert!(!engine.has("tploc"));
}

#[test]
fn firestorm_lock_force_and_inventory_name_rules() {
    let (mut engine, mut host) = setup();
    assert_eq!(
        engine.process_one(&mut host, "object-a", "addattach:head=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "detach:hud=n", true),
        CmdRet::FailedOption
    );
    assert_eq!(
        engine.process_one(&mut host, "object-a", "detach:head=force", true),
        CmdRet::Success
    );

    engine.process_owner_say(&mut host, "object-a", "@detach=n");
    assert!(!engine.can_detach_object(&host, "object-a", Some("chest")));
    engine.process_owner_say(&mut host, "object-a", "@detach=y");
    assert!(engine.can_detach_object(&host, "object-a", Some("chest")));

    engine.process_owner_say(&mut host, "object-b", "@remoutfit:shirt=n");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "remoutfit:shirt=force", true),
        CmdRet::Success
    );
    assert!(host.worn_layer("shirt"));

    engine.process_owner_say(&mut host, "object-a", "@getoutfitnames=1234");
    assert_eq!(host.last_reply().unwrap(), "shirt");
    assert_eq!(
        engine.process_one(&mut host, "object-a", "getoutfitnames:shirt=1234", true),
        CmdRet::FailedOption
    );
    engine.process_owner_say(&mut host, "object-a", "@getremoutfitnames=1234");
    assert_eq!(host.last_reply().unwrap(), "");
    engine.process_owner_say(&mut host, "object-b", "@remoutfit:shirt=y");
    engine.process_owner_say(&mut host, "object-a", "@getremoutfitnames=1234");
    assert_eq!(host.last_reply().unwrap(), "shirt");
    engine.process_owner_say(&mut host, "object-a", "@getaddoutfitnames=1234");
    assert!(host.last_reply().unwrap().contains("shirt"));
    engine.process_owner_say(&mut host, "object-a", "@getremattachnames=1234");
    assert_eq!(host.last_reply().unwrap(), "");

    engine.process_owner_say(&mut host, "object-a", "@findfolder:cuff&&uffs=1234");
    assert_eq!(host.last_reply().unwrap(), "Cuffs");
    engine.process_owner_say(&mut host, "object-a", "@findfolder:inbox=1234");
    assert_eq!(host.last_reply().unwrap(), "");

    engine.process_owner_say(&mut host, "object-a", "@accepttprequest=n");
    assert!(engine.auto_accept_tp_request("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    engine.process_owner_say(&mut host, "object-a", "@camzoommin:2=n");
    let (fov_min, _) = engine.camera_fov_limits().unwrap();
    assert!((fov_min - 0.5235).abs() < 0.001);
    engine.process_owner_say(&mut host, "object-a", "@recvim:10;20=n,@recvim:5;8=n");
    engine.process_owner_say(&mut host, "object-a", "@recvim:10;20=y");
    host.nearby = vec![("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb".into(), 6.0)];
    assert!(engine.can_recv_im(&host, "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"));
    assert!(engine.can_unwear_item("Cuffs", None, Some("chest"), true, true));
}
