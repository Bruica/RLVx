// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Firestorm RLVa command dictionary, in `rlvhelper.cpp` addEntry order.

use crate::types::{BhvrFlags, OptionKind, ParamType};

#[derive(Clone, Debug)]
pub struct DictEntry {
    pub name: &'static str,
    pub param_type: ParamType,
    pub option: OptionKind,
    pub flags: BhvrFlags,
    pub canonical: &'static str,
}

const fn e(
    name: &'static str,
    param_type: ParamType,
    option: OptionKind,
    flags: BhvrFlags,
    canonical: &'static str,
) -> DictEntry {
    DictEntry {
        name,
        param_type,
        option,
        flags,
        canonical,
    }
}

const A: ParamType = ParamType::Add;
const F: ParamType = ParamType::Force;
const R: ParamType = ParamType::Reply;
const N: OptionKind = OptionKind::None;
const NE: OptionKind = OptionKind::NoneOrException;
const EX: OptionKind = OptionKind::Exception;
const NM: OptionKind = OptionKind::NoneOrModifier;
const M: OptionKind = OptionKind::Modifier;
const FO: OptionKind = OptionKind::Folder;
const CH: OptionKind = OptionKind::Channel;
const NO: OptionKind = OptionKind::Notify;
const ANY: OptionKind = OptionKind::Any;
const Z: BhvrFlags = BhvrFlags::empty();

fn flags(strict: bool, experimental: bool, synonym: bool, deprecated: bool, extended: bool) -> BhvrFlags {
    let mut f = Z;
    if strict {
        f = f.union(BhvrFlags::STRICT);
    }
    if experimental {
        f = f.union(BhvrFlags::EXPERIMENTAL);
    }
    if synonym {
        f = f.union(BhvrFlags::SYNONYM);
    }
    if deprecated {
        f = f.union(BhvrFlags::DEPRECATED);
    }
    if extended {
        f = f.union(BhvrFlags::EXTENDED);
    }
    f
}

/// Full Firestorm dictionary, experimental commands included.
pub fn firestorm_entries() -> Vec<DictEntry> {
    vec![
        e("acceptpermission", A, N, Z, "acceptpermission"),
        e("accepttp", A, NE, flags(true, false, false, false, false), "accepttp"),
        e("accepttprequest", A, NE, flags(true, false, false, false, true), "accepttprequest"),
        e("addattach", A, NE, Z, "addattach"),
        e("addoutfit", A, NE, Z, "addoutfit"),
        e("allowidle", A, N, flags(false, true, false, false, false), "allowidle"),
        e("alwaysrun", A, N, Z, "alwaysrun"),
        e("attachthis", A, FO, Z, "attachthis"),
        e("attachallthis", A, FO, Z, "attachthis"),
        e("attachthis_except", A, FO, Z, "attachthis_except"),
        e("attachallthis_except", A, FO, Z, "attachthis_except"),
        e("buy", A, N, Z, "buy"),
        e("chatwhisper", A, N, Z, "chatwhisper"),
        e("chatnormal", A, N, Z, "chatnormal"),
        e("chatshout", A, N, Z, "chatshout"),
        e("detach", A, NE, Z, "detach"),
        e("detachthis", A, FO, Z, "detachthis"),
        e("detachallthis", A, FO, Z, "detachthis"),
        e("detachthis_except", A, FO, Z, "detachthis_except"),
        e("detachallthis_except", A, FO, Z, "detachthis_except"),
        e("edit", A, NE, Z, "edit"),
        e("editattach", A, N, Z, "editattach"),
        e("editobj", A, EX, Z, "editobj"),
        e("editworld", A, N, Z, "editworld"),
        e("viewtransparent", A, N, flags(false, true, false, false, false), "viewtransparent"),
        e("viewwireframe", A, N, flags(false, true, false, false, false), "viewwireframe"),
        e("emote", A, N, Z, "emote"),
        e("fartouch", A, NM, Z, "fartouch"),
        e("fly", A, N, Z, "fly"),
        e("interact", A, N, flags(false, false, false, false, true), "interact"),
        e("jump", A, N, Z, "jump"),
        e("notify", A, NO, Z, "notify"),
        e("pay", A, N, Z, "pay"),
        e("permissive", A, N, Z, "permissive"),
        e("recvchat", A, NE, flags(true, false, false, false, false), "recvchat"),
        e("recvchatfrom", A, EX, flags(true, false, false, false, false), "recvchatfrom"),
        e("recvemote", A, NE, flags(true, false, false, false, false), "recvemote"),
        e("recvemotefrom", A, EX, flags(true, false, false, false, false), "recvemotefrom"),
        e("recvim", A, NE, flags(true, false, false, false, false), "recvim"),
        e("recvimfrom", A, EX, flags(true, false, false, false, false), "recvimfrom"),
        e("redirchat", A, CH, Z, "redirchat"),
        e("rediremote", A, CH, Z, "rediremote"),
        e("remattach", A, NE, Z, "remattach"),
        e("remoutfit", A, NE, Z, "remoutfit"),
        e("rez", A, N, Z, "rez"),
        e("sendchannel", A, NM, flags(true, false, false, false, false), "sendchannel"),
        e("sendchannel_except", A, EX, flags(true, true, false, false, false), "sendchannel_except"),
        e("sendchat", A, N, Z, "sendchat"),
        e("sendim", A, NE, flags(true, false, false, false, false), "sendim"),
        e("sendimto", A, EX, flags(true, false, false, false, false), "sendimto"),
        e("sendgesture", A, N, flags(false, true, false, false, false), "sendgesture"),
        e("setdebug", A, N, Z, "setdebug"),
        e("setenv", A, N, Z, "setenv"),
        e("setgroup", A, N, Z, "setgroup"),
        e("share", A, NE, flags(true, false, false, false, false), "share"),
        e("sharedunwear", A, N, flags(false, false, false, false, true), "sharedunwear"),
        e("sharedwear", A, N, flags(false, false, false, false, true), "sharedwear"),
        e("showhovertext", A, NE, Z, "showhovertext"),
        e("showhovertextall", A, N, Z, "showhovertextall"),
        e("showhovertexthud", A, N, Z, "showhovertexthud"),
        e("showhovertextworld", A, N, Z, "showhovertextworld"),
        e("showinv", A, N, Z, "showinv"),
        e("showloc", A, N, Z, "showloc"),
        e("showminimap", A, N, Z, "showminimap"),
        e("shownames", A, NE, flags(true, false, false, false, false), "shownames"),
        e("shownametags", A, NE, flags(true, false, false, false, false), "shownametags"),
        e("shownearby", A, N, flags(false, true, false, false, false), "shownearby"),
        e("showself", A, N, flags(false, true, false, false, false), "showself"),
        e("showselfhead", A, N, flags(false, true, false, false, false), "showselfhead"),
        e("showworldmap", A, N, Z, "showworldmap"),
        e("sit", A, N, Z, "sit"),
        e("sittp", A, NM, Z, "sittp"),
        e("standtp", A, N, Z, "standtp"),
        e("startim", A, NE, flags(true, false, false, false, false), "startim"),
        e("startimto", A, EX, flags(true, false, false, false, false), "startimto"),
        e("temprun", A, N, Z, "temprun"),
        e("touchall", A, N, Z, "touchall"),
        e("touchattach", A, NE, Z, "touchattach"),
        e("touchattachother", A, NE, Z, "touchattachother"),
        e("touchattachself", A, N, Z, "touchattachself"),
        e("touchfar", A, NM, flags(false, false, true, false, false), "fartouch"),
        e("touchhud", A, NE, flags(false, false, false, false, true), "touchhud"),
        e("touchme", A, N, Z, "touchme"),
        e("touchthis", A, EX, Z, "touchthis"),
        e("touchworld", A, NE, Z, "touchworld"),
        e("tplm", A, N, Z, "tplm"),
        e("tploc", A, N, Z, "tploc"),
        e("tplocal", A, NM, flags(false, true, false, false, false), "tplocal"),
        e("tplure", A, NE, flags(true, false, false, false, false), "tplure"),
        e("tprequest", A, NE, flags(true, false, false, false, true), "tprequest"),
        e("unsharedunwear", A, N, Z, "unsharedunwear"),
        e("unsharedwear", A, N, Z, "unsharedwear"),
        e("unsit", A, N, Z, "unsit"),
        e("viewnote", A, N, Z, "viewnote"),
        e("viewscript", A, N, Z, "viewscript"),
        e("viewtexture", A, N, Z, "viewtexture"),
        e("setcam", A, N, Z, "setcam"),
        e("setcam_avdist", A, M, Z, "setcam_avdist"),
        e("setcam_avdistmin", A, M, flags(false, true, false, false, false), "setcam_avdistmin"),
        e("setcam_avdistmax", A, M, flags(false, true, false, false, false), "setcam_avdistmax"),
        e("setcam_origindistmin", A, M, flags(false, true, false, false, false), "setcam_origindistmin"),
        e("setcam_origindistmax", A, M, flags(false, true, false, false, false), "setcam_origindistmax"),
        e("setcam_eyeoffset", A, M, Z, "setcam_eyeoffset"),
        e("setcam_eyeoffsetscale", A, M, Z, "setcam_eyeoffsetscale"),
        e("setcam_focusoffset", A, M, Z, "setcam_focusoffset"),
        e("setcam_fovmin", A, M, Z, "setcam_fovmin"),
        e("setcam_fovmax", A, M, Z, "setcam_fovmax"),
        e("setcam_mouselook", A, N, Z, "setcam_mouselook"),
        e("setcam_textures", A, NM, Z, "setcam_textures"),
        e("setcam_unlock", A, N, Z, "setcam_unlock"),
        e("camavdist", A, M, flags(false, false, true, true, false), "setcam_avdist"),
        e("camdistmin", A, M, flags(false, false, true, true, false), "setcam_avdistmin"),
        e("camdistmax", A, M, flags(false, false, true, true, false), "setcam_avdistmax"),
        e("camtextures", A, NM, flags(false, false, true, true, false), "setcam_textures"),
        e("camzoommin", A, M, flags(false, false, false, true, false), "camzoommin"),
        e("camzoommax", A, M, flags(false, false, false, true, false), "camzoommax"),
        e("camunlock", A, N, flags(false, false, true, true, false), "setcam_unlock"),
        e("setoverlay", A, N, Z, "setoverlay"),
        e("setoverlay_touch", A, N, Z, "setoverlay_touch"),
        e("setoverlay_tween", F, ANY, Z, "setoverlay_tween"),
        e("setsphere", A, N, Z, "setsphere"),
        e("attach", F, FO, Z, "attach"),
        e("attachall", F, FO, Z, "attachall"),
        e("attachover", F, FO, Z, "attachover"),
        e("attachallover", F, FO, Z, "attachallover"),
        e("attachthis", F, FO, Z, "attachthis"),
        e("attachallthis", F, FO, Z, "attachallthis"),
        e("attachthisover", F, FO, Z, "attachthisover"),
        e("attachallthisover", F, FO, Z, "attachallthisover"),
        e("detach", F, ANY, Z, "detach"),
        e("detachall", F, FO, Z, "detachall"),
        e("detachthis", F, FO, Z, "detachthis"),
        e("detachallthis", F, FO, Z, "detachallthis"),
        e("remattach", F, ANY, Z, "remattach"),
        e("remoutfit", F, ANY, Z, "remoutfit"),
        e("addoutfit", F, FO, flags(false, false, true, false, false), "attach"),
        e("addoutfitall", F, FO, flags(false, false, true, false, false), "attachall"),
        e("addoutfitover", F, FO, flags(false, false, true, false, false), "attachover"),
        e("addoutfitallover", F, FO, flags(false, false, true, false, false), "attachallover"),
        e("addoutfitthis", F, FO, flags(false, false, true, false, false), "attachthis"),
        e("addoutfitallthis", F, FO, flags(false, false, true, false, false), "attachallthis"),
        e("addoutfitthisover", F, FO, flags(false, false, true, false, false), "attachthisover"),
        e("addoutfitallthisover", F, FO, flags(false, false, true, false, false), "attachallthisover"),
        e("attachoverorreplace", F, FO, flags(false, false, true, false, false), "attach"),
        e("attachalloverorreplace", F, FO, flags(false, false, true, false, false), "attachall"),
        e("attachthisoverorreplace", F, FO, flags(false, false, true, false, false), "attachthis"),
        e("attachallthisoverorreplace", F, FO, flags(false, false, true, false, false), "attachallthis"),
        e("adjustheight", F, ANY, Z, "adjustheight"),
        e("detachme", F, N, Z, "detachme"),
        e("fly", F, ANY, Z, "fly"),
        e("setcam_focus", F, ANY, flags(false, true, false, false, false), "setcam_focus"),
        e("setcam_eyeoffset", F, ANY, Z, "setcam_eyeoffset"),
        e("setcam_eyeoffsetscale", F, ANY, Z, "setcam_eyeoffsetscale"),
        e("setcam_focusoffset", F, ANY, Z, "setcam_focusoffset"),
        e("setcam_fov", F, ANY, flags(false, true, false, false, false), "setcam_fov"),
        e("setcam_mode", F, ANY, flags(false, true, false, false, false), "setcam_mode"),
        e("setgroup", F, ANY, Z, "setgroup"),
        e("sit", F, EX, Z, "sit"),
        e("sitground", F, N, Z, "sitground"),
        e("tpto", F, ANY, Z, "tpto"),
        e("unsit", F, N, Z, "unsit"),
        e("findfolder", R, FO, Z, "findfolder"),
        e("findfolders", R, FO, flags(false, false, false, false, true), "findfolders"),
        e("getaddattachnames", R, ANY, flags(false, true, false, false, false), "getaddattachnames"),
        e("getaddoutfitnames", R, ANY, flags(false, true, false, false, false), "getaddoutfitnames"),
        e("getattach", R, ANY, Z, "getattach"),
        e("getattachnames", R, ANY, flags(false, true, false, false, false), "getattachnames"),
        e("getcam_avdist", R, N, flags(false, true, false, false, false), "getcam_avdist"),
        e("getcam_avdistmin", R, N, flags(false, true, false, false, false), "getcam_avdistmin"),
        e("getcam_avdistmax", R, N, flags(false, true, false, false, false), "getcam_avdistmax"),
        e("getcam_fov", R, N, flags(false, true, false, false, false), "getcam_fov"),
        e("getcam_fovmin", R, N, flags(false, true, false, false, false), "getcam_fovmin"),
        e("getcam_fovmax", R, N, flags(false, true, false, false, false), "getcam_fovmax"),
        e("getcam_textures", R, N, flags(false, true, false, false, false), "getcam_textures"),
        e("getcommand", R, ANY, flags(false, false, false, false, true), "getcommand"),
        e("getgroup", R, N, Z, "getgroup"),
        e("getheightoffset", R, N, flags(false, false, false, false, true), "getheightoffset"),
        e("getinv", R, ANY, Z, "getinv"),
        e("getinvworn", R, ANY, Z, "getinvworn"),
        e("getoutfit", R, ANY, Z, "getoutfit"),
        e("getoutfitnames", R, ANY, flags(false, true, false, false, false), "getoutfitnames"),
        e("getpath", R, ANY, Z, "getpath"),
        e("getpathnew", R, ANY, Z, "getpathnew"),
        e("getremattachnames", R, ANY, flags(false, true, false, false, false), "getremattachnames"),
        e("getremoutfitnames", R, ANY, flags(false, true, false, false, false), "getremoutfitnames"),
        e("getsitid", R, N, Z, "getsitid"),
        e("getstatus", R, ANY, Z, "getstatus"),
        e("getstatusall", R, ANY, Z, "getstatusall"),
        e("version", R, ANY, Z, "version"),
        e("versionnew", R, ANY, Z, "versionnew"),
        e("versionnum", R, ANY, Z, "versionnum"),
    ]
}

pub fn active_entries(experimental: bool) -> Vec<DictEntry> {
    firestorm_entries()
        .into_iter()
        .filter(|entry| experimental || !entry.flags.contains(BhvrFlags::EXPERIMENTAL))
        .collect()
}

pub fn lookup<'a>(entries: &'a [DictEntry], name: &str, param_type: ParamType) -> Option<&'a DictEntry> {
    let want = match param_type {
        ParamType::Remove => ParamType::Add,
        other => other,
    };
    entries.iter().find(|entry| entry.name == name && entry.param_type == want)
}

pub fn getcommand_list(entries: &[DictEntry], filter: &str, param_type: Option<ParamType>, sep: &str) -> String {
    let mut names = Vec::new();
    for entry in entries {
        let type_ok = match param_type {
            None => true,
            Some(ParamType::Add) | Some(ParamType::Remove) => entry.param_type == ParamType::Add,
            Some(other) => entry.param_type == other,
        };
        if !type_ok {
            continue;
        }
        if filter.is_empty() || entry.name.contains(filter) {
            names.push(entry.name.to_string());
        }
        if entry.flags.contains(BhvrFlags::STRICT) {
            let sec = format!("{}_sec", entry.name);
            if filter.is_empty() || sec.contains(filter) {
                names.push(sec);
            }
        }
    }
    names.join(sep)
}

pub fn unique_names(entries: &[DictEntry]) -> Vec<String> {
    let mut names: Vec<String> = entries.iter().map(|e| e.name.to_string()).collect();
    names.sort();
    names.dedup();
    names
}

pub const EXPERIMENTAL_NAMES: &[&str] = &[
    "allowidle",
    "viewtransparent",
    "viewwireframe",
    "sendchannel_except",
    "sendchannel_except_sec",
    "sendgesture",
    "shownearby",
    "showself",
    "showselfhead",
    "tplocal",
    "setcam_avdistmin",
    "setcam_avdistmax",
    "setcam_origindistmin",
    "setcam_origindistmax",
    "setcam_focus",
    "setcam_fov",
    "setcam_mode",
    "getaddattachnames",
    "getaddoutfitnames",
    "getattachnames",
    "getcam_avdist",
    "getcam_avdistmin",
    "getcam_avdistmax",
    "getcam_fov",
    "getcam_fovmin",
    "getcam_fovmax",
    "getcam_textures",
    "getoutfitnames",
    "getremattachnames",
    "getremoutfitnames",
];

pub const RLV_ONLY_NAMES: &[&str] = &[
    "camdrawmin",
    "camdrawmax",
    "camdrawalphamin",
    "camdrawalphamax",
    "camdrawcolor",
    "defaultwear",
    "denypermission",
    "getblacklist",
    "versionnumbl",
    "getcam_zoom",
    "getcam_zoommin",
    "getcam_zoommax",
    "addoutfitoverorreplace",
    "addoutfitalloverorreplace",
    "addoutfitthisoverorreplace",
    "addoutfitallthisoverorreplace",
];
