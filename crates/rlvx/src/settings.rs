// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Firestorm RLVa settings that change command results.

/// Compatibility-mode matcher for `@versionnum`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompatRule {
    Creator(String),
    Name(String),
}

/// RLVa settings a viewer must persist and pass into the engine.
#[derive(Clone, Debug)]
pub struct Settings {
    pub enabled: bool,
    pub experimental: bool,
    pub enable_im_query: bool,
    pub enable_shared_wear: bool,
    pub enable_temp_attach: bool,
    pub no_set_env: bool,
    pub forbid_give_to_rlv: bool,
    pub hide_locked_layers: bool,
    pub hide_locked_attach: bool,
    pub hide_locked_inventory: bool,
    pub wear_replace_unlocked: bool,
    pub touch_this_ignore_clicks: bool,
    pub login_last_location: bool,
    pub wear_add_prefix: String,
    pub wear_replace_prefix: String,
    pub compatibility: Vec<CompatRule>,
    pub can_ooc: bool,
    pub show_ellipsis: bool,
    pub show_redirect_chat_typing: bool,
    /// 0 never, 1 PG, 2 Mature, 3 Adult. Matches Firestorm `RLVaExperienceMaturityThreshold`.
    pub experience_maturity_threshold: u8,
    pub blocked_experiences: Vec<String>,
}

/// Firestorm `RLVaBlockedExperiences` default.
pub const DEFAULT_BLOCKED_EXPERIENCE: &str = "bfe25fb4-222c-11e5-85a2-fa4c4ccaa202";

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            experimental: true,
            enable_im_query: true,
            enable_shared_wear: true,
            enable_temp_attach: true,
            no_set_env: false,
            forbid_give_to_rlv: false,
            hide_locked_layers: false,
            hide_locked_attach: false,
            hide_locked_inventory: false,
            wear_replace_unlocked: true,
            touch_this_ignore_clicks: false,
            login_last_location: true,
            wear_add_prefix: "+".into(),
            wear_replace_prefix: String::new(),
            compatibility: Vec::new(),
            can_ooc: true,
            show_ellipsis: true,
            show_redirect_chat_typing: false,
            experience_maturity_threshold: 2,
            blocked_experiences: vec![DEFAULT_BLOCKED_EXPERIENCE.into()],
        }
    }
}

impl Settings {
    pub fn matches_compat(&self, creator: &str, name: &str) -> bool {
        self.compatibility.iter().any(|rule| match rule {
            CompatRule::Creator(id) => id.eq_ignore_ascii_case(creator),
            CompatRule::Name(needle) => name.to_ascii_lowercase().contains(&needle.to_ascii_lowercase()),
        })
    }
}
