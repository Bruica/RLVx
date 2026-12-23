// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Attachment, wearable, and `#RLV` folder locks.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockMask {
    Add,
    Remove,
    Both,
}

impl LockMask {
    pub fn blocks_add(self) -> bool {
        matches!(self, Self::Add | Self::Both)
    }
    pub fn blocks_remove(self) -> bool {
        matches!(self, Self::Remove | Self::Both)
    }
}

#[derive(Clone, Debug)]
pub struct FolderLock {
    pub issuer: String,
    pub path: String,
    pub subtree: bool,
    pub mask: LockMask,
    pub allow: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LockState {
    pub attach_points: HashMap<String, Vec<(String, LockMask)>>,
    pub attach_objects: HashMap<String, HashSet<String>>,
    pub wearables: HashMap<String, Vec<(String, LockMask)>>,
    pub folders: Vec<FolderLock>,
}

impl LockState {
    pub fn add_attach_point(&mut self, point: &str, issuer: &str, mask: LockMask) {
        self.attach_points
            .entry(point.to_ascii_lowercase())
            .or_default()
            .push((issuer.to_string(), mask));
    }

    pub fn remove_attach_point(&mut self, point: &str, issuer: &str, mask: LockMask) {
        if let Some(list) = self.attach_points.get_mut(&point.to_ascii_lowercase()) {
            list.retain(|(id, held)| !(id == issuer && *held == mask));
        }
    }

    pub fn add_attach_object(&mut self, object_id: &str, issuer: &str) {
        self.attach_objects
            .entry(object_id.to_string())
            .or_default()
            .insert(issuer.to_string());
    }

    pub fn remove_attach_object(&mut self, object_id: &str, issuer: &str) {
        if let Some(set) = self.attach_objects.get_mut(object_id) {
            set.remove(issuer);
        }
    }

    pub fn add_wearable(&mut self, layer: &str, issuer: &str, mask: LockMask) {
        self.wearables
            .entry(layer.to_ascii_lowercase())
            .or_default()
            .push((issuer.to_string(), mask));
    }

    pub fn remove_wearable(&mut self, layer: &str, issuer: &str, mask: LockMask) {
        if let Some(list) = self.wearables.get_mut(&layer.to_ascii_lowercase()) {
            list.retain(|(id, held)| !(id == issuer && *held == mask));
        }
    }

    pub fn add_folder(&mut self, lock: FolderLock) {
        self.folders.push(lock);
    }

    pub fn remove_folder(&mut self, issuer: &str, path: &str, mask: LockMask, allow: bool) {
        self.folders.retain(|lock| {
            !(lock.issuer == issuer && lock.path == path && lock.mask == mask && lock.allow == allow)
        });
    }

    pub fn clear_issuer(&mut self, issuer: &str) {
        for list in self.attach_points.values_mut() {
            list.retain(|(id, _)| id != issuer);
        }
        for set in self.attach_objects.values_mut() {
            set.remove(issuer);
        }
        for list in self.wearables.values_mut() {
            list.retain(|(id, _)| id != issuer);
        }
        self.folders.retain(|lock| lock.issuer != issuer);
    }

    pub fn can_attach_point(&self, point: &str) -> bool {
        !self.point_blocked(point, true)
    }

    pub fn can_detach_point(&self, point: &str) -> bool {
        !self.point_blocked(point, false)
    }

    pub fn can_detach_object(&self, object_id: &str, point: Option<&str>) -> bool {
        if self
            .attach_objects
            .get(object_id)
            .map(|set| !set.is_empty())
            .unwrap_or(false)
        {
            return false;
        }
        point.map(|p| self.can_detach_point(p)).unwrap_or(true)
    }

    pub fn can_wear_layer(&self, layer: &str) -> bool {
        !self.wearable_blocked(layer, true)
    }

    pub fn can_remove_layer(&self, layer: &str) -> bool {
        !self.wearable_blocked(layer, false)
    }

    pub fn folder_allows(&self, path: &str, add: bool, shared: bool) -> bool {
        let path_l = path.to_ascii_lowercase();
        let mut denied = false;
        let mut allowed = false;
        for lock in &self.folders {
            if lock.mask.blocks_add() != add && lock.mask != LockMask::Both {
                if add && !lock.mask.blocks_add() {
                    continue;
                }
                if !add && !lock.mask.blocks_remove() {
                    continue;
                }
            }
            if folder_lock_matches(&path_l, &lock.path.to_ascii_lowercase(), lock.subtree, shared) {
                if lock.allow {
                    allowed = true;
                } else {
                    denied = true;
                }
            }
        }
        if allowed {
            true
        } else {
            !denied
        }
    }

    fn point_blocked(&self, point: &str, add: bool) -> bool {
        self.attach_points
            .get(&point.to_ascii_lowercase())
            .map(|list| {
                list.iter().any(|(_, mask)| {
                    if add {
                        mask.blocks_add()
                    } else {
                        mask.blocks_remove()
                    }
                })
            })
            .unwrap_or(false)
    }

    fn wearable_blocked(&self, layer: &str, add: bool) -> bool {
        self.wearables
            .get(&layer.to_ascii_lowercase())
            .map(|list| {
                list.iter().any(|(_, mask)| {
                    if add {
                        mask.blocks_add()
                    } else {
                        mask.blocks_remove()
                    }
                })
            })
            .unwrap_or(false)
    }
}

pub fn folder_lock_matches_path(path: &str, lock_path: &str, subtree: bool) -> bool {
    folder_lock_matches(path, lock_path, subtree, true)
}

fn folder_lock_matches(path: &str, lock_path: &str, subtree: bool, shared: bool) -> bool {
    if lock_path == "__root__" {
        return !shared;
    }
    if !shared {
        return false;
    }
    if lock_path.is_empty() {
        return true;
    }
    if path == lock_path {
        return true;
    }
    subtree && path.starts_with(&format!("{lock_path}/"))
}
