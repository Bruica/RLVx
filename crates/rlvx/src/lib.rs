// RLVx (RLV Extended)
// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// This library is free software; you can redistribute it and/or modify it
// under the terms of the GNU Lesser General Public License as published by
// the Free Software Foundation; version 2.1 of the License only.
//
// Portions of this crate implement RestrainedLove / RLVa command behavior
// derived from Kitty Barnett's RLVa, Copyright (c) 2009-2020, and from the
// Firestorm and Linden Lab viewer sources. Those sources remain under
// LGPL 2.1. This file was rewritten in Rust for RLVx in 2026.
// See LICENSE and NOTICE.

//! RLVx (RLV Extended): Firestorm RLVa command engine.

pub mod commands;
pub mod dictionary;
pub mod engine;
pub mod fake;
pub mod host;
pub mod locks;
pub mod parse;
pub mod settings;
pub mod types;

pub use engine::Engine;
pub use fake::FakeHost;
pub use host::{Host, ImQueryConsent, ObjectKind, ShowNameContext, WornItem};
pub use settings::{Settings, DEFAULT_BLOCKED_EXPERIENCE};
pub use types::{
    truncate_reply, CmdRet, Command, ParamType, IM_LIST_DENY, IM_LIST_SUFFIX, IM_STOP_ENDSESSION,
    IM_STOP_NOSESSION,
};

pub const CRATE_NAME: &str = "RLVx";
pub const CRATE_TITLE: &str = "RLV Extended";
