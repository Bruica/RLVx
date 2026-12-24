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
    /// True when this inventory item is a gesture. `@getinvworn` counts it worn only if `gesture_active`.
    pub gesture: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub children: Vec<Folder>,
    pub items: Vec<WornItem>,
    /// Folded point folders such as `.(chest)` count as part of the parent for `@getinvworn`.
    pub folded: bool,
}

/// Firestorm `@shownames` hide contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowNameContext {
    Default,
    TeleportOffer,
    TeleportRequest,
    Other,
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
    /// Busy auto-response IM. Firestorm uses this for deny, `@stopim`, and IM `@version`.
    fn send_busy_im(&mut self, avatar_id: &str, text: &str);
    /// Close the open P2P IM with this avatar. Used by `@stopim`.
    fn end_im_session(&mut self, avatar_id: &str);

    fn sit_target_exists(&self, target: &str) -> bool;
    fn sit(&mut self, target: &str);
    fn sit_ground(&mut self);
    fn unsit(&mut self);
    fn sitting_on(&self) -> Option<String>;
    /// True for an object sit and for a ground sit.
    fn is_sitting(&self) -> bool;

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
    fn set_group_role(&mut self, group: &str, role: &str) -> bool {
        let _ = role;
        self.set_group(group)
    }
    /// Group UUID and name pairs the agent belongs to.
    fn groups(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    fn attachment_points(&self) -> Vec<String>;
    fn worn_on_point(&self, point: &str) -> Vec<WornItem>;
    fn worn_layer(&self, layer: &str) -> bool;
    /// True when another wearable can be added on this layer. Clothing max is 5, body parts 1.
    fn can_add_wearable(&self, layer: &str) -> bool {
        let worn = self
            .worn_items()
            .iter()
            .filter(|item| item.layer.as_deref() == Some(layer))
            .count();
        let max = if matches!(layer, "shape" | "skin" | "hair" | "eyes") {
            1
        } else {
            5
        };
        worn < max
    }
    fn wear_folder(&mut self, path: &str, replace: bool, subtree: bool) -> bool;
    /// Wear one inventory item. Force wear uses this so locked items can be skipped.
    fn wear_item(&mut self, item: &WornItem, replace: bool) -> bool {
        self.wear_folder(&item.folder, replace, false)
    }
    fn gesture_active(&self, _item_id: &str) -> bool {
        false
    }
    fn detach_point(&mut self, point: &str) -> bool;
    fn detach_folder(&mut self, path: &str, subtree: bool) -> bool;
    fn detach_object(&mut self, object_id: &str) -> bool;
    fn remove_layer(&mut self, layer: &str) -> bool;
    /// Remove one worn item. Default falls back to the attachment object or the whole layer.
    fn remove_worn_item(&mut self, item: &WornItem) -> bool {
        if let Some(object_id) = &item.object_id {
            self.detach_object(object_id)
        } else if let Some(layer) = &item.layer {
            self.remove_layer(layer)
        } else {
            false
        }
    }
    fn shared_root(&self) -> Option<Folder>;
    fn find_shared_path(&self, query: &str, all: bool) -> Vec<String>;
    fn path_of_item(&self, item_id: &str, newer: bool) -> Option<String>;
    fn object_folder(&self, object_id: &str) -> Option<String>;
    fn object_folders(&self, object_id: &str) -> Vec<String> {
        self.object_folder(object_id).into_iter().collect()
    }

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
    fn overlay_exists(&self, _object_id: &str) -> bool {
        false
    }
    fn overlay_tween(&mut self, object_id: &str, alpha: Option<&str>, tint: Option<&str>, duration: f32) {
        let _ = duration;
        if let Some(alpha) = alpha {
            self.overlay_set(object_id, "alpha", Some(alpha));
        }
        if let Some(tint) = tint {
            self.overlay_set(object_id, "tint", Some(tint));
        }
    }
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
    /// True when the issuer object is still in the world or worn.
    fn object_exists(&self, _object_id: &str) -> bool {
        true
    }
    fn attachment_group(&self, point: &str) -> Option<&'static str> {
        match point.to_ascii_lowercase().as_str() {
            "skull" | "eye" | "left ear" | "right ear" | "nose" | "mouth" | "neck" | "jaw" => {
                Some("head")
            }
            "chest" | "left pec" | "right pec" | "belly" | "pelvis" | "spine" | "left wing"
            | "right wing" | "tail base" | "tail tip" | "avatar center" => Some("torso"),
            "left shoulder" | "right shoulder" | "left hand" | "right hand" | "left arm"
            | "right arm" | "left hind foot" | "right hind foot" => Some("arms"),
            "left foot" | "right foot" | "left leg" | "right leg" => Some("legs"),
            point if point.contains("hud") => Some("hud"),
            _ => None,
        }
    }
    fn attachment_is_hud(&self, point: &str) -> bool {
        self.attachment_group(point) == Some("hud")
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

/// Firestorm `LLWearableType` order used by `@getoutfitnames` and the add/rem name queries.
pub fn wearable_enum_order() -> [&'static str; 17] {
    [
        "shape",
        "skin",
        "hair",
        "eyes",
        "shirt",
        "pants",
        "shoes",
        "socks",
        "jacket",
        "gloves",
        "undershirt",
        "underpants",
        "skirt",
        "alpha",
        "tattoo",
        "physics",
        "universal",
    ]
}

pub fn is_body_part(layer: &str) -> bool {
    matches!(layer, "shape" | "skin" | "hair" | "eyes")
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
