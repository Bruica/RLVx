// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Shared RLVx types.

/// Result of processing one command, matching Firestorm `ERlvCmdRet` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmdRet {
    Success,
    SuccessUnset,
    SuccessDuplicate,
    SuccessDelayed,
    Retained,
    FailedSyntax,
    FailedOption,
    FailedParam,
    FailedUnknown,
    FailedLock,
    FailedDuplicate,
    FailedUnset,
    FailedBlocked,
    FailedDisabled,
    FailedNoBehaviour,
    FailedUnheldBehaviour,
    FailedNoSharedRoot,
    FailedThrottled,
}

impl CmdRet {
    pub fn is_success(self) -> bool {
        matches!(
            self,
            Self::Success | Self::SuccessUnset | Self::SuccessDuplicate | Self::SuccessDelayed | Self::Retained
        )
    }
}

/// Command parameter class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamType {
    Add,
    Remove,
    Force,
    Reply,
    Clear,
    Unknown,
}

impl ParamType {
    pub fn as_fixture(self) -> &'static str {
        match self {
            Self::Add | Self::Remove => "addrem",
            Self::Force => "force",
            Self::Reply => "reply",
            Self::Clear => "clear",
            Self::Unknown => "unknown",
        }
    }
}

/// How a command option is validated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    None,
    NoneOrException,
    Exception,
    NoneOrModifier,
    Modifier,
    Folder,
    Channel,
    Notify,
    Any,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BhvrFlags(u32);

impl BhvrFlags {
    pub const STRICT: Self = Self(1 << 0);
    pub const EXPERIMENTAL: Self = Self(1 << 1);
    pub const SYNONYM: Self = Self(1 << 2);
    pub const DEPRECATED: Self = Self(1 << 3);
    pub const EXTENDED: Self = Self(1 << 4);

    pub const fn empty() -> Self {
        Self(0)
    }
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// One parsed `@behaviour:option=param` command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub raw: String,
    pub behaviour: String,
    pub option: String,
    pub param: String,
    pub param_type: ParamType,
    pub strict: bool,
}

/// Chat volume used by whisper/normal/shout remapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatVolume {
    Whisper,
    Normal,
    Shout,
}

pub const DEBUG_CHANNEL: i32 = 2_147_483_647;
pub const RLV_VERSION: (i32, i32, i32) = (3, 4, 3);
pub const RLV_VERSION_COMPAT: (i32, i32, i32) = (2, 9, 28);
pub const RLVA_VERSION: (i32, i32, i32) = (2, 4, 2);
pub const RLVA_IMPL_ID: i32 = 13;
pub const MAX_REPLY_BYTES: usize = 1023;
pub const NULL_UUID: &str = "00000000-0000-0000-0000-000000000000";
pub const IM_LIST_DENY: &str =
    "*** The other party respectfully requests you mind your own business (bunnies made me do it!)";
pub const IM_LIST_SUFFIX: &str = "(Use @except to see the list of active exceptions)";
pub const IM_STOP_NOSESSION: &str = "*** The other party is not under a @startim restriction";
pub const IM_STOP_ENDSESSION: &str = "*** Session has been ended for the other party";
pub const SIM_ACCESS_PG: u8 = 13;
pub const SIM_ACCESS_MATURE: u8 = 21;
pub const SIM_ACCESS_ADULT: u8 = 42;
pub const BLOCKED_NAME_TTL_SECS: f64 = 300.0;
pub const MIN_HOVER_Z: f32 = -3.0;
pub const MAX_HOVER_Z: f32 = 3.0;
pub const TPLOCAL_DEFAULT: f32 = 256.0;
pub const DEFAULT_FIELD_OF_VIEW: f32 = 1.047;
pub const SETGROUP_THROTTLE_SECS: f64 = 60.0;
pub const ISSUER_LOOKUP_MISS_LIMIT: u8 = 20;

pub fn version_num(compat: bool) -> String {
    let (maj, min, patch) = if compat { RLV_VERSION_COMPAT } else { RLV_VERSION };
    format!("{maj}{min:02}{patch:02}00")
}

pub fn version_impl_num() -> String {
    let (maj, min, patch) = RLVA_VERSION;
    format!("{maj}{min:02}{patch:02}{RLVA_IMPL_ID:02}")
}

pub fn version_string(legacy: bool, compat: bool) -> String {
    let (maj, min, patch) = if compat { RLV_VERSION_COMPAT } else { RLV_VERSION };
    let (amaj, amin, apatch) = RLVA_VERSION;
    let product = if legacy { "RestrainedLife" } else { "RestrainedLove" };
    format!("{product} viewer v{maj}.{min}.{patch} (RLVa {amaj}.{amin}.{apatch})")
}

pub fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, b) in bytes.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if *b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

pub fn truncate_reply(text: &str) -> String {
    if text.len() <= MAX_REPLY_BYTES {
        return text.to_string();
    }
    let mut cut = MAX_REPLY_BYTES;
    while cut > 0 && !text.is_char_boundary(cut) {
        cut -= 1;
    }
    text[..cut].to_string()
}

pub fn split_im(text: &str, split: char) -> Vec<String> {
    if text.len() <= MAX_REPLY_BYTES {
        return vec![text.to_string()];
    }
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if rest.len() <= MAX_REPLY_BYTES {
            out.push(rest.to_string());
            break;
        }
        let mut cut = MAX_REPLY_BYTES;
        while cut > 0 && !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        if let Some(pos) = rest[..cut].rfind(split) {
            if pos > 0 {
                cut = pos;
            }
        }
        out.push(rest[..cut].to_string());
        rest = rest[cut..].trim_start_matches(split);
    }
    out
}

pub fn split_reply(text: &str) -> Vec<String> {
    if text.len() <= MAX_REPLY_BYTES {
        return vec![text.to_string()];
    }
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if rest.len() <= MAX_REPLY_BYTES {
            out.push(rest.to_string());
            break;
        }
        let mut cut = MAX_REPLY_BYTES;
        while cut > 0 && !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        if let Some(pos) = rest[..cut].rfind('/') {
            if pos > 0 {
                cut = pos;
            }
        }
        out.push(rest[..cut].to_string());
        rest = rest[cut..].trim_start_matches('/');
    }
    out
}
