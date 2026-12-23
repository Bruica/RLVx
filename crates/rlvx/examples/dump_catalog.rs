// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
use rlvx::dictionary::firestorm_entries;
use rlvx::types::BhvrFlags;

fn main() {
    for entry in firestorm_entries() {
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
        println!(
            "{} {} {}",
            entry.name,
            entry.param_type.as_fixture(),
            flags.join(",")
        );
    }
}
