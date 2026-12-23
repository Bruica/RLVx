// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Command family markers. Handlers live on the engine so restriction state stays in one place.

pub const RESTRICTION: &str = "restriction";
pub const FORCE: &str = "force";
pub const REPLY: &str = "reply";
