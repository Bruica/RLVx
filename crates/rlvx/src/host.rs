// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Viewer host surface. The engine owns restriction state; the host owns world actions.

use crate::settings::Settings;
use crate::types::ChatVolume;
use std::collections::HashMap;

/// How the viewer classifies an object for touch, edit, and sit checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    World,
    OwnAttach,
    OtherAttach,
    Hud,
    Avatar,
}

/// Answer to an IM `@list` or `@except` request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImQueryConsent {
    Allow,
    Deny,
    Pending,
}

#[derive(Clone, Debug)]
pub struct WornItem {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub point: Option<String>,
    pub layer: Option<String>,
    pub nostrip: bool,
    pub shared: bool,
    pub object_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub name: String,
    pub children: Vec<Folder>,
    pub items: Vec<WornItem>,
}

/// Host callbacks used by the RLVx engine.
pub trait Host {
    fn is_ready(&self) -> bool;
    fn agent_id(&self) -> &str;
    fn is_console_object(&self, object_id: &str) -> bool;
    fn is_compatibility_object(&self, object_id: &str) -> bool;
    fn enable_im_query(&self) -> bool;
    fn now_secs(&self) -> f64;
    fn approve_im_query(&mut self, _sender: &str, _command: &str) -> ImQueryConsent {
        ImQueryConsent::Deny
    }

    fn send_reply(&mut self, channel: i32, text: &str);
    fn send_notify(&mut self, channel: i32, text: &str);
    fn send_im(&mut self, avatar_id: &str, text: &str);

    fn sit_target_exists(&self, target: &str) -> bool;
    fn sit(&mut self, target: &str);
    fn sit_ground(&mut self);
    fn unsit(&mut self);
    fn sitting_on(&self) -> Option<String>;

    fn set_flying(&mut self, flying: bool);
    fn is_flying(&self) -> bool;
    fn set_rotation(&mut self, radians: f32);
    fn set_hover_m(&mut self, meters: f32);
    fn hover_m(&self) -> f32;
    fn pelvis_to_foot(&self) -> f32;

    fn teleport_global(&mut self, x: f64, y: f64, z: f64, look_at: Option<f32>);
    fn teleport_region(&mut self, region: &str, x: f64, y: f64, z: f64, look_at: Option<f32>);

    fn active_group(&self) -> String;
    fn set_group(&mut self, group: &str) -> bool;

    fn attachment_points(&self) -> Vec<String>;
    fn worn_on_point(&self, point: &str) -> Vec<WornItem>;
    fn worn_layer(&self, layer: &str) -> bool;
    fn wear_folder(&mut self, path: &str, replace: bool, subtree: bool) -> bool;
    fn detach_point(&mut self, point: &str) -> bool;
    fn detach_folder(&mut self, path: &str, subtree: bool) -> bool;
    fn detach_object(&mut self, object_id: &str) -> bool;
    fn remove_layer(&mut self, layer: &str) -> bool;
    fn shared_root(&self) -> Option<Folder>;
    fn find_shared_path(&self, query: &str, all: bool) -> Vec<String>;
    fn path_of_item(&self, item_id: &str, newer: bool) -> Option<String>;
    fn object_folder(&self, object_id: &str) -> Option<String>;

    fn camera_distance(&self) -> f32;
    fn camera_fov(&self) -> f32;
    fn set_camera_fov(&mut self, fov: f32);
    fn set_camera_focus(&mut self, target: &str);
    fn set_camera_mode(&mut self, mode: &str);
    fn set_eye_offset(&mut self, value: &str);
    fn set_eye_offset_scale(&mut self, value: f32);
    fn set_focus_offset(&mut self, value: &str);

    fn debug_get(&self, name: &str) -> Option<String>;
    fn debug_set(&mut self, name: &str, value: &str) -> bool;
    fn env_get(&self, name: &str) -> Option<String>;
    fn env_set(&mut self, name: &str, value: &str) -> bool;

    fn overlay_create(&mut self, object_id: &str);
    fn overlay_remove(&mut self, object_id: &str);
    fn overlay_set(&mut self, object_id: &str, key: &str, value: Option<&str>);
    fn sphere_create(&mut self, object_id: &str) -> bool;
    fn sphere_remove(&mut self, object_id: &str);
    fn sphere_set(&mut self, object_id: &str, key: &str, value: Option<&str>);
    fn sphere_count(&self) -> usize;

    fn nearby_avatars(&self) -> Vec<(String, f32)>;
    fn remap_chat(&self, volume: ChatVolume) -> ChatVolume;

    fn record_action(&mut self, action: &str);
    fn last_replies(&self) -> &[(i32, String)];

    fn settings(&self) -> Settings {
        Settings::default()
    }
    fn is_sitting(&self) -> bool {
        self.sitting_on().is_some()
    }
    fn object_root(&self, object_id: &str) -> String {
        object_id.to_string()
    }
    fn object_kind(&self, _object_id: &str) -> ObjectKind {
        ObjectKind::World
    }
    fn object_owner(&self, _object_id: &str) -> Option<String> {
        None
    }
    fn object_attach_point(&self, _object_id: &str) -> Option<String> {
        None
    }
    fn distance_to_object(&self, _object_id: &str) -> f32 {
        0.0
    }
    /// Distance from the agent to the clicked point. `offset` is object-local, matching Firestorm pick offset.
    fn distance_to_object_at(&self, object_id: &str, _offset: [f32; 3]) -> f32 {
        self.distance_to_object(object_id)
    }
    /// True when shared inventory and worn attachments are ready for object-context wear.
    fn inventory_ready(&self) -> bool {
        true
    }
    /// Apply queued force-wear and force-detach work. Firestorm does this before lock changes.
    fn flush_pending_wear(&mut self) {}
    fn distance_to_avatar(&self, avatar_id: &str) -> Option<f32> {
        self.nearby_avatars()
            .into_iter()
            .find(|(id, _)| id == avatar_id)
            .map(|(_, dist)| dist)
    }
    fn has_open_session(&self, _id: &str) -> bool {
        false
    }
    fn hover_available(&self) -> bool {
        true
    }
    fn worn_items(&self) -> Vec<WornItem> {
        Vec::new()
    }
    fn item_folder(&self, _item_id: &str) -> Option<String> {
        None
    }
    fn item_is_shared(&self, _item_id: &str) -> bool {
        false
    }
    fn item_nostrip(&self, _item_id: &str) -> bool {
        false
    }
    fn is_temp_attachment(&self, _object_id: &str) -> bool {
        false
    }
    fn object_name(&self, object_id: &str) -> String {
        object_id.to_string()
    }
    fn lookup_name(&self, _id: &str) -> Option<String> {
        None
    }
}

pub fn wearable_layers() -> [&'static str; 17] {
    [
        "gloves",
        "jacket",
        "pants",
        "shirt",
        "shoes",
        "skirt",
        "socks",
        "underpants",
        "undershirt",
        "skin",
        "eyes",
        "hair",
        "shape",
        "alpha",
        "tattoo",
        "physics",
        "universal",
    ]
}

pub fn debug_settings() -> HashMap<&'static str, (bool, bool)> {
    // name -> (read, write)
    HashMap::from([
        ("avatarsex", (true, true)),
        ("aspectratio", (true, false)),
        ("renderresolutiondivisor", (true, true)),
        ("rlvaforbidgivetorldv", (true, false)),
        ("rlvanosetenv", (true, false)),
        ("windlightuseatmosshaders", (true, false)),
    ])
}

pub fn env_settings() -> &'static [&'static str] {
    &[
        "asset",
        "preset",
        "daycycle",
        "daytime",
        "ambient",
        "bluedensity",
        "bluehorizon",
        "densitymultiplier",
        "distancemultiplier",
        "dropletradius",
        "hazedensity",
        "hazehorizon",
        "icelevel",
        "maxaltitude",
        "moisturelevel",
        "scenegamma",
        "cloudcolor",
        "cloudcoverage",
        "clouddensity",
        "clouddetail",
        "cloudscale",
        "cloudscroll",
        "cloudtexture",
        "cloudvariance",
        "moonbrightness",
        "moonscale",
        "moontexture",
        "sunglowsize",
        "sunglowfocus",
        "sunlightcolor",
        "sunscale",
        "suntexture",
        "starbrightness",
        "sunazimuth",
        "sunelevation",
        "moonazimuth",
        "moonelevation",
        "eastangle",
        "sunmoonposition",
        "cloud",
        "sunmooncolor",
    ]
}
