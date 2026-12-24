// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! In-memory host used by tests and the example binary.

use crate::host::{wearable_layers, Folder, Host, ImQueryConsent, ObjectKind, WornItem};
use crate::types::ChatVolume;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct FakeHost {
    pub ready: bool,
    pub agent_id: String,
    pub replies: Vec<(i32, String)>,
    pub notifies: Vec<(i32, String)>,
    pub ims: Vec<(String, String)>,
    pub busy_ims: Vec<(String, String)>,
    pub open_sessions: HashSet<String>,
    pub actions: Vec<String>,
    pub sitting_on: Option<String>,
    pub sitting_ground: bool,
    pub flying: bool,
    pub hover_m: f32,
    pub pelvis_to_foot: f32,
    pub group: String,
    pub fov: f32,
    pub camera_distance: f32,
    pub rotation: f32,
    pub worn: Vec<WornItem>,
    pub inventory: Folder,
    pub debug: HashMap<String, String>,
    pub env: HashMap<String, String>,
    pub overlays: HashMap<String, HashMap<String, String>>,
    pub spheres: HashMap<String, HashMap<String, String>>,
    pub nearby: Vec<(String, f32)>,
    pub objects: HashSet<String>,
    pub object_folders: HashMap<String, String>,
    pub compat: HashSet<String>,
    pub now: f64,
    pub enable_im_query: bool,
    pub console_id: String,
    pub has_shared_root: bool,
    pub inventory_ready: bool,
    pub queue_wear: bool,
    pub pending_wear: Vec<(String, bool, bool)>,
    pub im_consent: ImQueryConsent,
    pub temp_attachments: HashSet<String>,
    pub object_names: HashMap<String, String>,
    pub seat_roots: HashMap<String, String>,
    pub groups: Vec<(String, String)>,
    pub group_role: String,
}

impl FakeHost {
    pub fn fixture() -> Self {
        let shirt = WornItem {
            id: "11111111-1111-1111-1111-111111111111".into(),
            name: "Shirt".into(),
            folder: "Outfit".into(),
            point: None,
            layer: Some("shirt".into()),
            nostrip: false,
            shared: true,
            object_id: None,
            gesture: false,
        };
        let cuff = WornItem {
            id: "22222222-2222-2222-2222-222222222222".into(),
            name: "Cuff".into(),
            folder: "Cuffs".into(),
            point: Some("chest".into()),
            layer: None,
            nostrip: true,
            shared: true,
            object_id: Some("object-a".into()),
            gesture: false,
        };
        let inventory = Folder {
            id: "folder-rlv".into(),
            name: "#RLV".into(),
            children: vec![
                Folder {
                    id: "folder-outfit".into(),
                    name: "Outfit".into(),
                    children: vec![],
                    items: vec![shirt.clone()],
                    folded: false,
                },
                Folder {
                    id: "folder-cuffs".into(),
                    name: "Cuffs".into(),
                    children: vec![Folder {
                        id: "folder-cuffs-chest".into(),
                        name: ".(chest)".into(),
                        children: vec![],
                        items: vec![cuff.clone()],
                        folded: true,
                    }],
                    items: vec![],
                    folded: false,
                },
                Folder {
                    id: "folder-secret".into(),
                    name: ".secret".into(),
                    children: vec![],
                    items: vec![],
                    folded: false,
                },
                Folder {
                    id: "folder-inbox".into(),
                    name: "~inbox".into(),
                    children: vec![],
                    items: vec![],
                    folded: false,
                },
            ],
            items: vec![],
            folded: false,
        };
        let mut debug = HashMap::new();
        debug.insert("avatarsex".into(), "0".into());
        debug.insert("aspectratio".into(), "1.0".into());
        debug.insert("renderresolutiondivisor".into(), "1".into());
        debug.insert("rlvaforbidgivetorldv".into(), "0".into());
        debug.insert("rlvanosetenv".into(), "0".into());
        debug.insert("windlightuseatmosshaders".into(), "1".into());
        let mut env = HashMap::new();
        env.insert("daytime".into(), "-1".into());
        env.insert("preset".into(), "Default".into());

        Self {
            ready: true,
            agent_id: "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa".into(),
            replies: Vec::new(),
            notifies: Vec::new(),
            ims: Vec::new(),
            busy_ims: Vec::new(),
            open_sessions: HashSet::new(),
            actions: Vec::new(),
            sitting_on: None,
            sitting_ground: false,
            flying: false,
            hover_m: 0.0,
            pelvis_to_foot: 1.0,
            group: "none".into(),
            fov: 1.047,
            camera_distance: 3.0,
            rotation: 0.0,
            worn: vec![shirt, cuff],
            inventory,
            debug,
            env,
            overlays: HashMap::new(),
            spheres: HashMap::new(),
            nearby: vec![
                ("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb".into(), 4.0),
                ("cccccccc-cccc-cccc-cccc-cccccccccccc".into(), 20.0),
            ],
            objects: HashSet::from([
                "dddddddd-dddd-dddd-dddd-dddddddddddd".into(),
                "object-a".into(),
                "object-b".into(),
            ]),
            object_folders: HashMap::from([("object-a".into(), "Cuffs".into())]),
            compat: HashSet::new(),
            now: 0.0,
            enable_im_query: true,
            console_id: "console".into(),
            has_shared_root: true,
            inventory_ready: true,
            queue_wear: false,
            pending_wear: Vec::new(),
            im_consent: ImQueryConsent::Allow,
            temp_attachments: HashSet::new(),
            object_names: HashMap::from([
                ("object-a".into(), "Cuff Object".into()),
                ("object-b".into(), "World Object".into()),
            ]),
            seat_roots: HashMap::new(),
            groups: vec![(
                "11111111-2222-3333-4444-555555555555".into(),
                "Test Group".into(),
            )],
            group_role: String::new(),
        }
    }

    pub fn last_reply(&self) -> Option<&str> {
        self.replies.last().map(|(_, text)| text.as_str())
    }
}

fn find_folder<'a>(folder: &'a Folder, path: &str) -> Option<&'a Folder> {
    if path.is_empty() {
        return Some(folder);
    }
    let mut current = folder;
    for part in path.split('/').filter(|p| !p.is_empty()) {
        let part_l = part.to_ascii_lowercase();
        current = current
            .children
            .iter()
            .find(|child| child.name.eq_ignore_ascii_case(&part_l))
            .or_else(|| {
                current.children.iter().find(|child| {
                    !child.name.starts_with('.') && child.name.to_ascii_lowercase().contains(&part_l)
                })
            })?;
    }
    Some(current)
}

impl Host for FakeHost {
    fn is_ready(&self) -> bool {
        self.ready
    }
    fn agent_id(&self) -> &str {
        &self.agent_id
    }
    fn is_console_object(&self, object_id: &str) -> bool {
        object_id == self.console_id || object_id == self.agent_id
    }
    fn is_compatibility_object(&self, object_id: &str) -> bool {
        self.compat.contains(object_id)
    }
    fn enable_im_query(&self) -> bool {
        self.enable_im_query
    }
    fn approve_im_query(&mut self, _sender: &str, _command: &str) -> ImQueryConsent {
        self.im_consent
    }
    fn object_root(&self, object_id: &str) -> String {
        self.seat_roots
            .get(object_id)
            .cloned()
            .unwrap_or_else(|| object_id.to_string())
    }
    fn is_temp_attachment(&self, object_id: &str) -> bool {
        self.temp_attachments.contains(object_id)
    }
    fn object_name(&self, object_id: &str) -> String {
        self.object_names
            .get(object_id)
            .cloned()
            .unwrap_or_else(|| object_id.to_string())
    }
    fn lookup_name(&self, id: &str) -> Option<String> {
        self.object_names.get(id).cloned()
    }
    fn object_attach_point(&self, object_id: &str) -> Option<String> {
        if object_id == "object-a" {
            Some("chest".into())
        } else {
            None
        }
    }
    fn object_owner(&self, object_id: &str) -> Option<String> {
        if object_id == "object-a" {
            Some(self.agent_id.clone())
        } else {
            None
        }
    }
    fn distance_to_object(&self, _object_id: &str) -> f32 {
        1.0
    }
    fn distance_to_object_at(&self, object_id: &str, offset: [f32; 3]) -> f32 {
        let extra = (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
        self.distance_to_object(object_id) + extra
    }
    fn inventory_ready(&self) -> bool {
        self.inventory_ready
    }
    fn flush_pending_wear(&mut self) {
        let pending = std::mem::take(&mut self.pending_wear);
        let queued = self.queue_wear;
        self.queue_wear = false;
        for (path, replace, subtree) in pending {
            let _ = self.wear_folder(&path, replace, subtree);
        }
        self.queue_wear = queued;
    }
    fn now_secs(&self) -> f64 {
        self.now
    }
    fn send_reply(&mut self, channel: i32, text: &str) {
        self.replies.push((channel, text.to_string()));
    }
    fn send_notify(&mut self, channel: i32, text: &str) {
        self.notifies.push((channel, text.to_string()));
    }
    fn send_im(&mut self, avatar_id: &str, text: &str) {
        self.ims.push((avatar_id.to_string(), text.to_string()));
    }
    fn send_busy_im(&mut self, avatar_id: &str, text: &str) {
        self.busy_ims.push((avatar_id.to_string(), text.to_string()));
    }
    fn end_im_session(&mut self, avatar_id: &str) {
        self.open_sessions.remove(avatar_id);
        self.actions.push(format!("endim:{avatar_id}"));
    }
    fn has_open_session(&self, id: &str) -> bool {
        self.open_sessions.contains(id)
    }
    fn sit_target_exists(&self, target: &str) -> bool {
        self.objects.contains(target)
    }
    fn sit(&mut self, target: &str) {
        self.sitting_on = Some(target.to_string());
        self.sitting_ground = false;
        self.actions.push(format!("sit:{target}"));
    }
    fn sit_ground(&mut self) {
        self.sitting_on = None;
        self.sitting_ground = true;
        self.actions.push("sitground".into());
    }
    fn unsit(&mut self) {
        self.sitting_on = None;
        self.sitting_ground = false;
        self.actions.push("unsit".into());
    }
    fn sitting_on(&self) -> Option<String> {
        self.sitting_on.clone()
    }
    fn is_sitting(&self) -> bool {
        self.sitting_on.is_some() || self.sitting_ground
    }
    fn set_flying(&mut self, flying: bool) {
        self.flying = flying;
        self.actions.push(format!("fly:{flying}"));
    }
    fn is_flying(&self) -> bool {
        self.flying
    }
    fn set_rotation(&mut self, radians: f32) {
        self.rotation = radians;
        self.actions.push(format!("setrot:{radians}"));
    }
    fn set_hover_m(&mut self, meters: f32) {
        self.hover_m = meters;
        self.actions.push(format!("hover:{meters}"));
    }
    fn hover_m(&self) -> f32 {
        self.hover_m
    }
    fn pelvis_to_foot(&self) -> f32 {
        self.pelvis_to_foot
    }
    fn teleport_global(&mut self, x: f64, y: f64, z: f64, look_at: Option<f32>) {
        self.actions.push(format!("tpto:{x}/{y}/{z}/{look_at:?}"));
    }
    fn teleport_region(&mut self, region: &str, x: f64, y: f64, z: f64, look_at: Option<f32>) {
        self.actions
            .push(format!("tpto:{region}/{x}/{y}/{z}/{look_at:?}"));
    }
    fn active_group(&self) -> String {
        self.group.clone()
    }
    fn set_group(&mut self, group: &str) -> bool {
        self.group = if group.eq_ignore_ascii_case("none") {
            "none".into()
        } else {
            group.to_string()
        };
        self.actions.push(format!("setgroup:{}", self.group));
        true
    }
    fn set_group_role(&mut self, group: &str, role: &str) -> bool {
        if !self.set_group(group) {
            return false;
        }
        self.group_role = role.to_string();
        self.actions.push(format!("setgrouprole:{role}"));
        true
    }
    fn groups(&self) -> Vec<(String, String)> {
        self.groups.clone()
    }
    fn object_exists(&self, object_id: &str) -> bool {
        self.objects.contains(object_id) || object_id == self.console_id || object_id == self.agent_id
    }
    fn overlay_exists(&self, object_id: &str) -> bool {
        self.overlays.contains_key(object_id)
    }
    fn overlay_tween(&mut self, object_id: &str, alpha: Option<&str>, tint: Option<&str>, duration: f32) {
        if let Some(alpha) = alpha {
            self.overlay_set(object_id, "alpha", Some(alpha));
        }
        if let Some(tint) = tint {
            self.overlay_set(object_id, "tint", Some(tint));
        }
        self.actions
            .push(format!("overlaytween:{object_id}:{duration}"));
    }
    fn attachment_points(&self) -> Vec<String> {
        vec!["chest".into(), "skull".into(), "left hand".into()]
    }
    fn worn_on_point(&self, point: &str) -> Vec<WornItem> {
        self.worn
            .iter()
            .filter(|item| item.point.as_deref() == Some(point))
            .cloned()
            .collect()
    }
    fn worn_layer(&self, layer: &str) -> bool {
        self.worn
            .iter()
            .any(|item| item.layer.as_deref() == Some(layer))
    }
    fn worn_items(&self) -> Vec<WornItem> {
        self.worn.clone()
    }
    fn object_kind(&self, object_id: &str) -> ObjectKind {
        if object_id == "object-a" {
            ObjectKind::OwnAttach
        } else {
            ObjectKind::World
        }
    }
    fn wear_folder(&mut self, path: &str, replace: bool, subtree: bool) -> bool {
        if self.queue_wear {
            if find_folder(&self.inventory, path).is_none() {
                return false;
            }
            self.pending_wear
                .push((path.to_string(), replace, subtree));
            self.actions
                .push(format!("wear-queued:{path}:{replace}:{subtree}"));
            return true;
        }
        let Some(folder) = find_folder(&self.inventory, path) else {
            return false;
        };
        let mut items = folder.items.clone();
        if subtree {
            fn collect(folder: &Folder, items: &mut Vec<WornItem>) {
                items.extend(folder.items.clone());
                for child in &folder.children {
                    collect(child, items);
                }
            }
            for child in &folder.children {
                collect(child, &mut items);
            }
        }
        if items.is_empty() && folder.items.is_empty() && folder.children.is_empty() {
            return path.is_empty() || find_folder(&self.inventory, path).is_some();
        }
        for item in items {
            if replace {
                if let Some(layer) = &item.layer {
                    self.worn.retain(|worn| worn.layer.as_ref() != Some(layer));
                }
                if let Some(point) = &item.point {
                    self.worn.retain(|worn| worn.point.as_ref() != Some(point) || worn.nostrip);
                }
            }
            if !self.worn.iter().any(|worn| worn.id == item.id) {
                self.worn.push(item);
            }
        }
        self.actions.push(format!("wear:{path}:{replace}:{subtree}"));
        true
    }
    fn wear_item(&mut self, item: &WornItem, replace: bool) -> bool {
        if self.queue_wear {
            self.pending_wear
                .push((item.folder.clone(), replace, false));
            self.actions
                .push(format!("wear-item-queued:{}:{replace}", item.id));
            return true;
        }
        if replace {
            if let Some(layer) = &item.layer {
                self.worn.retain(|worn| worn.layer.as_ref() != Some(layer));
            }
            if let Some(point) = &item.point {
                self.worn
                    .retain(|worn| worn.point.as_ref() != Some(point) || worn.nostrip);
            }
        }
        if !self.worn.iter().any(|worn| worn.id == item.id) {
            self.worn.push(item.clone());
        }
        self.actions.push(format!("wear-item:{}:{replace}", item.id));
        true
    }
    fn detach_point(&mut self, point: &str) -> bool {
        self.worn.retain(|item| item.point.as_deref() != Some(point) || item.nostrip);
        self.actions.push(format!("detach:{point}"));
        true
    }
    fn detach_folder(&mut self, path: &str, _subtree: bool) -> bool {
        self.worn.retain(|item| item.folder != path || item.nostrip);
        self.actions.push(format!("detachfolder:{path}"));
        true
    }
    fn detach_object(&mut self, object_id: &str) -> bool {
        self.worn
            .retain(|item| item.object_id.as_deref() != Some(object_id));
        self.actions.push(format!("detachme:{object_id}"));
        true
    }
    fn remove_layer(&mut self, layer: &str) -> bool {
        self.worn.retain(|item| item.layer.as_deref() != Some(layer));
        self.actions.push(format!("remoutfit:{layer}"));
        true
    }
    fn remove_worn_item(&mut self, item: &WornItem) -> bool {
        self.worn.retain(|worn| worn.id != item.id);
        self.actions.push(format!("remitem:{}", item.id));
        true
    }
    fn shared_root(&self) -> Option<Folder> {
        if self.has_shared_root {
            Some(self.inventory.clone())
        } else {
            None
        }
    }
    fn find_shared_path(&self, query: &str, all: bool) -> Vec<String> {
        let mut out = Vec::new();
        fn walk(folder: &Folder, prefix: &str, query: &str, all: bool, out: &mut Vec<String>) {
            for child in &folder.children {
                if child.name.starts_with('.') {
                    continue;
                }
                let path = if prefix.is_empty() {
                    child.name.clone()
                } else {
                    format!("{prefix}/{}", child.name)
                };
                if child.name.to_ascii_lowercase().contains(&query.to_ascii_lowercase()) {
                    out.push(path.clone());
                    if !all {
                        return;
                    }
                }
                walk(child, &path, query, all, out);
            }
        }
        walk(&self.inventory, "", query, all, &mut out);
        out
    }
    fn path_of_item(&self, item_id: &str, _newer: bool) -> Option<String> {
        self.worn
            .iter()
            .find(|item| item.id == item_id)
            .map(|item| item.folder.clone())
    }
    fn object_folder(&self, object_id: &str) -> Option<String> {
        self.object_folders.get(object_id).cloned()
    }
    fn camera_distance(&self) -> f32 {
        self.camera_distance
    }
    fn camera_fov(&self) -> f32 {
        self.fov
    }
    fn set_camera_fov(&mut self, fov: f32) {
        self.fov = fov;
        self.actions.push(format!("fov:{fov}"));
    }
    fn set_camera_focus(&mut self, target: &str) {
        self.actions.push(format!("focus:{target}"));
    }
    fn set_camera_mode(&mut self, mode: &str) {
        self.actions.push(format!("cammode:{mode}"));
    }
    fn set_eye_offset(&mut self, value: &str) {
        self.actions.push(format!("eye:{value}"));
    }
    fn set_eye_offset_scale(&mut self, value: f32) {
        self.actions.push(format!("eyescale:{value}"));
    }
    fn set_focus_offset(&mut self, value: &str) {
        self.actions.push(format!("focusoff:{value}"));
    }
    fn debug_get(&self, name: &str) -> Option<String> {
        self.debug.get(&name.to_ascii_lowercase()).cloned()
    }
    fn debug_set(&mut self, name: &str, value: &str) -> bool {
        self.debug
            .insert(name.to_ascii_lowercase(), value.to_string());
        true
    }
    fn env_get(&self, name: &str) -> Option<String> {
        self.env.get(&name.to_ascii_lowercase()).cloned()
    }
    fn env_set(&mut self, name: &str, value: &str) -> bool {
        if name.eq_ignore_ascii_case("daytime") {
            if let Ok(v) = value.parse::<f32>() {
                if !(0.0..=1.0).contains(&v) && v != -1.0 {
                    return false;
                }
            } else {
                return false;
            }
        }
        self.env
            .insert(name.to_ascii_lowercase(), value.to_string());
        true
    }
    fn overlay_create(&mut self, object_id: &str) {
        self.overlays.entry(object_id.to_string()).or_default();
    }
    fn overlay_remove(&mut self, object_id: &str) {
        self.overlays.remove(object_id);
    }
    fn overlay_set(&mut self, object_id: &str, key: &str, value: Option<&str>) {
        if let Some(map) = self.overlays.get_mut(object_id) {
            match value {
                Some(v) => {
                    map.insert(key.to_string(), v.to_string());
                }
                None => {
                    map.remove(key);
                }
            }
        }
    }
    fn sphere_create(&mut self, object_id: &str) -> bool {
        if self.spheres.len() >= 6 && !self.spheres.contains_key(object_id) {
            return false;
        }
        self.spheres.entry(object_id.to_string()).or_default();
        true
    }
    fn sphere_remove(&mut self, object_id: &str) {
        self.spheres.remove(object_id);
    }
    fn sphere_set(&mut self, object_id: &str, key: &str, value: Option<&str>) {
        if let Some(map) = self.spheres.get_mut(object_id) {
            match value {
                Some(v) => {
                    map.insert(key.to_string(), v.to_string());
                }
                None => {
                    map.remove(key);
                }
            }
        }
    }
    fn sphere_count(&self) -> usize {
        self.spheres.len()
    }
    fn nearby_avatars(&self) -> Vec<(String, f32)> {
        self.nearby.clone()
    }
    fn remap_chat(&self, volume: ChatVolume) -> ChatVolume {
        volume
    }
    fn record_action(&mut self, action: &str) {
        self.actions.push(action.to_string());
    }
    fn last_replies(&self) -> &[(i32, String)] {
        &self.replies
    }
}

pub fn outfit_bits(host: &FakeHost) -> String {
    wearable_layers()
        .iter()
        .map(|layer| if host.worn_layer(layer) { '1' } else { '0' })
        .collect()
}
