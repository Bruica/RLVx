// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Restriction engine: locks, exceptions, queries, and command dispatch.

use crate::dictionary::{active_entries, getcommand_list, lookup, DictEntry};
use crate::host::{
    debug_settings, env_settings, is_body_part, wearable_enum_order, wearable_layers, Host,
    ImQueryConsent, ObjectKind,
};
use crate::locks::{FolderLock, LockMask, LockState};
use crate::parse::{is_valid_reply_channel, parse_command, split_ownersay};
use crate::settings::Settings;
use crate::types::{
    is_uuid, split_im, truncate_reply, version_impl_num, version_num, version_string, BhvrFlags,
    ChatVolume, CmdRet, Command, OptionKind, ParamType, BLOCKED_NAME_TTL_SECS, IM_LIST_DENY,
    IM_LIST_SUFFIX, IM_STOP_ENDSESSION, IM_STOP_NOSESSION, ISSUER_LOOKUP_MISS_LIMIT, MAX_HOVER_Z,
    DEFAULT_FIELD_OF_VIEW, MIN_HOVER_Z, NULL_UUID, SETGROUP_THROTTLE_SECS, SIM_ACCESS_ADULT,
    SIM_ACCESS_MATURE, SIM_ACCESS_PG,
};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug)]
struct HeldCommand {
    raw: String,
    behaviour: String,
    option: String,
    canonical: String,
    strict: bool,
}

#[derive(Clone, Debug, Default)]
struct ObjectState {
    commands: Vec<HeldCommand>,
    looked_up: bool,
    lookup_misses: u8,
}

#[derive(Clone, Debug)]
struct NotifyListen {
    object_id: String,
    channel: i32,
    filter: String,
}

/// RLVx engine. Experimental commands default on, matching Firestorm.
pub struct Engine {
    experimental: bool,
    settings: Settings,
    entries: Vec<DictEntry>,
    objects: BTreeMap<String, ObjectState>,
    blocked: HashSet<String>,
    blocked_names: Vec<(String, f64)>,
    pending_ground_sit: bool,
    retained: Vec<(String, String)>,
    pending_im: Vec<(String, String)>,
    notify: Vec<NotifyListen>,
    modifiers: HashMap<String, Vec<(String, f32)>>,
    im_limits: HashMap<String, Vec<(String, f32, Option<f32>)>>,
    group_throttle_until: f64,
    group_throttle_owner: Option<String>,
    exclusive: HashMap<String, String>,
    locks: LockState,
}

impl Engine {
    pub fn new(experimental: bool) -> Self {
        let mut settings = Settings::default();
        settings.experimental = experimental;
        Self::with_settings(settings)
    }

    pub fn with_settings(settings: Settings) -> Self {
        Self {
            experimental: settings.experimental,
            entries: active_entries(settings.experimental),
            settings,
            objects: BTreeMap::new(),
            blocked: HashSet::new(),
            blocked_names: Vec::new(),
            pending_ground_sit: false,
            retained: Vec::new(),
            pending_im: Vec::new(),
            notify: Vec::new(),
            modifiers: HashMap::new(),
            im_limits: HashMap::new(),
            group_throttle_until: 0.0,
            group_throttle_owner: None,
            exclusive: HashMap::new(),
            locks: LockState::default(),
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.experimental = settings.experimental;
        self.entries = active_entries(settings.experimental);
        self.settings = settings;
    }

    pub fn on_attach<H: Host>(&mut self, host: &mut H, object_id: &str) {
        self.resolve_blocked_attachment(host, object_id);
        if self.object_has(object_id, "detach") && host.object_kind(object_id) == ObjectKind::OwnAttach {
            self.locks
                .add_attach_object(&host.object_root(object_id), object_id);
        }
    }

    pub fn on_stand<H: Host>(&mut self, host: &mut H) {
        if !self.pending_ground_sit {
            return;
        }
        self.pending_ground_sit = false;
        if !host.is_sitting() {
            host.sit_ground();
        }
    }

    pub fn can_detach_object<H: Host>(&self, host: &H, object_id: &str, point: Option<&str>) -> bool {
        if !self.locks.can_detach_object(object_id, point) {
            return false;
        }
        if let Some(item) = host.worn_items().into_iter().find(|item| {
            item.object_id
                .as_deref()
                .map(|id| host.object_root(id) == object_id || id == object_id)
                .unwrap_or(false)
        }) {
            return self.can_unwear_item(
                &item.folder,
                item.layer.as_deref(),
                item.point.as_deref().or(point),
                item.shared,
                false,
            );
        }
        true
    }

    pub fn clear_issuer(&mut self, object_id: &str) {
        self.blocked.remove(object_id);
        self.objects.remove(object_id);
        self.locks.clear_issuer(object_id);
        self.notify.retain(|listen| listen.object_id != object_id);
        self.exclusive.retain(|_, holder| holder != object_id);
        for values in self.modifiers.values_mut() {
            values.retain(|(id, _)| id != object_id);
        }
        self.modifiers.retain(|_, values| !values.is_empty());
        for values in self.im_limits.values_mut() {
            values.retain(|(id, _, _)| id != object_id);
        }
        self.im_limits.retain(|_, values| !values.is_empty());
    }

    pub fn experimental(&self) -> bool {
        self.experimental
    }

    pub fn is_compatibility_object(&self, creator: &str, name: &str) -> bool {
        self.settings.matches_compat(creator, name)
    }

    pub fn folder_wear_replace(&self, folder_name: &str) -> Option<bool> {
        if !self.settings.wear_add_prefix.is_empty() && folder_name.starts_with(&self.settings.wear_add_prefix) {
            return Some(false);
        }
        if !self.settings.wear_replace_prefix.is_empty()
            && folder_name.starts_with(&self.settings.wear_replace_prefix)
        {
            return Some(true);
        }
        None
    }

    pub fn entries(&self) -> &[DictEntry] {
        &self.entries
    }

    pub fn block_object(&mut self, object_id: &str) {
        self.blocked.insert(object_id.to_string());
    }

    pub fn unblock_object(&mut self, object_id: &str) {
        self.blocked.remove(object_id);
    }

    pub fn is_allowed_experience(&self, experience_id: &str, maturity: u8) -> bool {
        let min = match self.settings.experience_maturity_threshold {
            0 => return false,
            1 => SIM_ACCESS_PG,
            2 => SIM_ACCESS_MATURE,
            _ => SIM_ACCESS_ADULT,
        };
        self.settings.enable_temp_attach
            && min <= maturity
            && !self
                .settings
                .blocked_experiences
                .iter()
                .any(|id| id == experience_id)
    }

    pub fn on_experience_attach<H: Host>(
        &mut self,
        host: &H,
        experience_id: &str,
        maturity: u8,
        object_name: &str,
    ) {
        self.expire_blocked_names(host);
        if !self.is_allowed_experience(experience_id, maturity)
            && !self.blocked_names.iter().any(|(name, _)| name == object_name)
        {
            self.blocked_names
                .push((object_name.to_string(), host.now_secs()));
        }
    }

    pub fn has_unresolved_blocked_object<H: Host>(&mut self, host: &H) -> bool {
        self.expire_blocked_names(host);
        !self.blocked_names.is_empty()
    }

    pub fn on_gc<H: Host>(&mut self, host: &mut H) {
        self.expire_blocked_names(host);
        let ids: Vec<String> = self.objects.keys().cloned().collect();
        for object_id in ids {
            if host.object_exists(&object_id) {
                if let Some(obj) = self.objects.get_mut(&object_id) {
                    obj.looked_up = true;
                    obj.lookup_misses = 0;
                }
                continue;
            }
            let expire = self.objects.get(&object_id).is_some_and(|obj| {
                obj.looked_up || obj.lookup_misses + 1 > ISSUER_LOOKUP_MISS_LIMIT
            });
            if expire {
                let _ = self.process_one(host, &object_id, "clear", true);
                self.clear_issuer(&object_id);
            } else if let Some(obj) = self.objects.get_mut(&object_id) {
                obj.lookup_misses = obj.lookup_misses.saturating_add(1);
            }
        }
    }

    pub fn resolve_blocked_attachment<H: Host>(&mut self, host: &mut H, object_id: &str) {
        self.expire_blocked_names(host);
        if !host.is_temp_attachment(object_id) {
            return;
        }
        let name = host.object_name(object_id);
        if let Some(idx) = self
            .blocked_names
            .iter()
            .position(|(blocked, _)| blocked == &name)
        {
            self.blocked_names.remove(idx);
            self.blocked.insert(object_id.to_string());
            let _ = self.process_one(host, object_id, "clear", true);
        }
    }

    fn expire_blocked_names<H: Host>(&mut self, host: &H) {
        let now = host.now_secs();
        self.blocked_names
            .retain(|(_, added)| now - *added < BLOCKED_NAME_TTL_SECS);
    }

    fn source_blocked(&self, object_id: &str) -> bool {
        self.blocked.contains(object_id)
    }

    pub fn process_retained<H: Host>(&mut self, host: &mut H) {
        let pending = std::mem::take(&mut self.retained);
        let mut iter = pending.into_iter();
        while let Some((object_id, command)) = iter.next() {
            let ret = self.process_one(host, &object_id, &command, true);
            if ret == CmdRet::SuccessDelayed {
                for rest in iter {
                    self.retained.push(rest);
                }
                break;
            }
        }
    }

    pub fn process_owner_say<H: Host>(&mut self, host: &mut H, object_id: &str, message: &str) -> Vec<CmdRet> {
        if host.is_temp_attachment(object_id) && !self.settings.enable_temp_attach {
            return Vec::new();
        }
        let mut results = Vec::new();
        for command in split_ownersay(message) {
            results.push(self.process_one(host, object_id, &command, true));
        }
        results
    }

    pub fn process_one<H: Host>(&mut self, host: &mut H, object_id: &str, command: &str, from_object: bool) -> CmdRet {
        if !self.settings.enabled {
            return CmdRet::FailedDisabled;
        }
        if !host.is_ready() {
            self.retained.push((object_id.to_string(), command.to_string()));
            return CmdRet::Retained;
        }
        let parsed = match parse_command(command) {
            Ok(cmd) => cmd,
            Err(ret) => return ret,
        };
        if from_object && host.is_temp_attachment(object_id) && !self.settings.enable_temp_attach {
            return CmdRet::FailedDisabled;
        }
        self.expire_blocked_names(host);
        if self.source_blocked(object_id)
            && parsed.param_type != ParamType::Remove
            && parsed.param_type != ParamType::Clear
        {
            return CmdRet::FailedBlocked;
        }
        let ret = self.dispatch(host, object_id, &parsed);
        if ret == CmdRet::SuccessDelayed {
            self.retained.push((object_id.to_string(), command.to_string()));
        }
        if from_object && matches!(parsed.param_type, ParamType::Add | ParamType::Remove | ParamType::Clear) {
            self.emit_notify(host, &parsed);
        }
        ret
    }

    pub fn process_im_query<H: Host>(&mut self, host: &mut H, sender: &str, message: &str) -> bool {
        if message == "@stopim" {
            if !self.can_start_im_now(host, sender, true) {
                host.send_busy_im(sender, IM_STOP_ENDSESSION);
                if host.has_open_session(sender) {
                    host.end_im_session(sender);
                }
                return true;
            }
            if !self.settings.enable_im_query || !host.enable_im_query() {
                return false;
            }
            host.send_busy_im(sender, IM_STOP_NOSESSION);
            return true;
        }
        if !self.settings.enable_im_query || !host.enable_im_query() {
            return false;
        }
        match message {
            "@version" => {
                host.send_busy_im(sender, &version_string(false, false));
                true
            }
            "@list" | "@except" => {
                match host.approve_im_query(sender, message) {
                    ImQueryConsent::Allow => self.send_im_query_reply(host, sender, message),
                    ImQueryConsent::Deny => host.send_busy_im(sender, IM_LIST_DENY),
                    ImQueryConsent::Pending => {
                        if !self
                            .pending_im
                            .iter()
                            .any(|(id, cmd)| id == sender && cmd == message)
                        {
                            self.pending_im
                                .push((sender.to_string(), message.to_string()));
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub fn pending_im_queries(&self) -> &[(String, String)] {
        &self.pending_im
    }

    pub fn answer_im_query<H: Host>(&mut self, host: &mut H, sender: &str, command: &str, allow: bool) -> bool {
        let Some(idx) = self
            .pending_im
            .iter()
            .position(|(id, cmd)| id == sender && cmd == command)
        else {
            return false;
        };
        self.pending_im.remove(idx);
        if allow {
            self.send_im_query_reply(host, sender, command);
        } else {
            host.send_busy_im(sender, IM_LIST_DENY);
        }
        true
    }

    fn send_im_query_reply<H: Host>(&self, host: &mut H, sender: &str, command: &str) {
        let text = if command == "@list" {
            format!("{}\n{}", self.behaviour_dump(host, false), IM_LIST_SUFFIX)
        } else {
            self.behaviour_dump(host, true)
        };
        for part in split_im(&text, '\n') {
            host.send_im(sender, &part);
        }
    }

    pub fn has(&self, behaviour: &str) -> bool {
        self.objects.values().any(|obj| {
            obj.commands
                .iter()
                .any(|cmd| Self::command_matches(cmd, behaviour) && Self::counts_as_has(cmd))
        })
    }

    pub fn has_except(&self, behaviour: &str, object_id: &str) -> bool {
        self.objects.iter().any(|(id, obj)| {
            id != object_id
                && obj
                    .commands
                    .iter()
                    .any(|cmd| Self::command_matches(cmd, behaviour) && Self::counts_as_has(cmd))
        })
    }

    pub fn has_exception(&self, behaviour: &str) -> bool {
        self.objects.values().any(|obj| {
            obj.commands
                .iter()
                .any(|cmd| Self::command_matches(cmd, behaviour) && Self::is_exception_command(cmd))
        })
    }

    pub fn can_sit(&self) -> bool {
        !self.has("sit")
    }
    pub fn can_unsit(&self) -> bool {
        !self.has("unsit")
    }
    pub fn can_jump(&self) -> bool {
        !self.has("jump")
    }
    pub fn can_fly(&self) -> bool {
        !self.has("fly")
    }
    pub fn can_accept_permission(&self) -> bool {
        !self.has("acceptpermission")
    }
    pub fn can_show_name_tag(&self, avatar_id: &str, agent_id: &str, distance: f32) -> bool {
        if avatar_id == agent_id {
            return true;
        }
        if !self.has("shownametags") {
            return true;
        }
        if self.is_exception("shownametags", avatar_id) {
            return true;
        }
        let dist = self.modifier_min("shownametags", 0.0);
        dist != 0.0 && distance < dist
    }

    fn dispatch<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command) -> CmdRet {
        if cmd.param_type == ParamType::Clear {
            return self.process_clear(host, object_id, cmd);
        }
        if let Some(ret) = self.dispatch_extension(host, object_id, cmd) {
            return ret;
        }

        let mut name = cmd.behaviour.as_str();
        let mut strict = cmd.strict;
        if let Some(stripped) = name.strip_suffix("_sec") {
            name = stripped;
            strict = true;
        }
        let Some(entry) = lookup(&self.entries, name, cmd.param_type).cloned() else {
            return if cmd.param_type == ParamType::Reply {
                self.fail_reply(host, object_id, cmd, CmdRet::FailedUnknown)
            } else if cmd.param_type == ParamType::Force {
                CmdRet::FailedUnknown
            } else {
                CmdRet::FailedParam
            };
        };
        if strict && !entry.flags.contains(BhvrFlags::STRICT) {
            return CmdRet::FailedUnknown;
        }
        if let Err(ret) = validate_option(&entry, &cmd.option, cmd.param_type) {
            return if cmd.param_type == ParamType::Reply {
                self.fail_reply(host, object_id, cmd, ret)
            } else {
                ret
            };
        }

        match cmd.param_type {
            ParamType::Add => self.add_restriction(host, object_id, cmd, &entry, strict),
            ParamType::Remove => self.remove_restriction(host, object_id, cmd, &entry),
            ParamType::Force => self.force(host, object_id, cmd, &entry),
            ParamType::Reply => self.reply(host, object_id, cmd, &entry),
            _ => CmdRet::FailedParam,
        }
    }

    fn dispatch_extension<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command) -> Option<CmdRet> {
        let name = cmd.behaviour.as_str();
        if name == "setrot" {
            if cmd.param_type != ParamType::Force {
                return Some(CmdRet::FailedParam);
            }
            let Ok(mut angle) = cmd.option.parse::<f32>() else {
                return Some(CmdRet::FailedOption);
            };
            angle = std::f32::consts::FRAC_PI_2 - angle;
            host.set_rotation(angle);
            return Some(CmdRet::Success);
        }
        if let Some(setting) = name.strip_prefix("getdebug_") {
            if cmd.param_type != ParamType::Reply {
                return Some(CmdRet::FailedParam);
            }
            let key = setting.to_ascii_lowercase();
            let allowed = debug_settings();
            let Some((read, _)) = allowed.get(key.as_str()) else {
                return Some(self.fail_reply(host, object_id, cmd, CmdRet::FailedUnknown));
            };
            if !read {
                return Some(self.fail_reply(host, object_id, cmd, CmdRet::FailedDisabled));
            }
            let value = host.debug_get(&key).unwrap_or_default();
            return Some(self.send_reply(host, object_id, cmd, &value, CmdRet::Success));
        }
        if let Some(setting) = name.strip_prefix("setdebug_") {
            if cmd.param_type != ParamType::Force {
                return Some(CmdRet::FailedParam);
            }
            if self.has_except("setdebug", object_id) {
                return Some(CmdRet::FailedLock);
            }
            let key = setting.to_ascii_lowercase();
            let allowed = debug_settings();
            let Some((_, write)) = allowed.get(key.as_str()) else {
                return Some(CmdRet::FailedUnknown);
            };
            if !write {
                return Some(CmdRet::FailedDisabled);
            }
            if !host.debug_set(&key, &cmd.option) {
                return Some(CmdRet::FailedOption);
            }
            return Some(CmdRet::Success);
        }
        if let Some(setting) = name.strip_prefix("getenv_") {
            if cmd.param_type != ParamType::Reply {
                return Some(CmdRet::FailedParam);
            }
            if !env_settings().contains(&setting) {
                return Some(self.fail_reply(host, object_id, cmd, CmdRet::FailedUnknown));
            }
            let value = host.env_get(setting).unwrap_or_default();
            return Some(self.send_reply(host, object_id, cmd, &value, CmdRet::Success));
        }
        if let Some(setting) = name.strip_prefix("setenv_") {
            if cmd.param_type != ParamType::Force {
                return Some(CmdRet::FailedParam);
            }
            if self.settings.no_set_env {
                return Some(CmdRet::FailedDisabled);
            }
            if self.has_except("setenv", object_id) {
                return Some(CmdRet::FailedLock);
            }
            if !env_settings().contains(&setting) {
                return Some(CmdRet::FailedUnknown);
            }
            if !host.env_set(setting, &cmd.option) {
                return Some(CmdRet::FailedOption);
            }
            return Some(CmdRet::Success);
        }
        if let Some(modifier) = name.strip_prefix("setoverlay_") {
            if matches!(modifier, "touch" | "tween") {
                return None;
            }
            if cmd.param_type != ParamType::Force {
                return Some(CmdRet::FailedParam);
            }
            if !self.object_has(object_id, "setoverlay") {
                return Some(CmdRet::FailedUnheldBehaviour);
            }
            if !matches!(modifier, "alpha" | "texture" | "tint") {
                return Some(CmdRet::FailedUnknown);
            }
            if modifier == "texture" && !cmd.option.is_empty() && !is_uuid(&cmd.option) {
                return Some(CmdRet::FailedOption);
            }
            host.overlay_set(
                object_id,
                modifier,
                if cmd.option.is_empty() {
                    None
                } else {
                    Some(cmd.option.as_str())
                },
            );
            return Some(CmdRet::Success);
        }
        if let Some(modifier) = name.strip_prefix("setsphere_") {
            if cmd.param_type != ParamType::Force {
                return Some(CmdRet::FailedParam);
            }
            if !self.object_has(object_id, "setsphere") {
                return Some(CmdRet::FailedUnheldBehaviour);
            }
            if !matches!(
                modifier,
                "mode" | "origin" | "color" | "distmin" | "distmax" | "distextend" | "param" | "tween" | "valuemin" | "valuemax"
            ) {
                return Some(CmdRet::FailedUnknown);
            }
            host.sphere_set(
                object_id,
                modifier,
                if cmd.option.is_empty() {
                    None
                } else {
                    Some(cmd.option.as_str())
                },
            );
            return Some(CmdRet::Success);
        }
        None
    }

    fn add_restriction<H: Host>(
        &mut self,
        host: &mut H,
        object_id: &str,
        cmd: &Command,
        entry: &DictEntry,
        strict: bool,
    ) -> CmdRet {
        if entry.canonical == "setenv" && self.settings.no_set_env {
            return CmdRet::FailedDisabled;
        }
        if host.object_exists(object_id) {
            if let Some(obj) = self.objects.get_mut(object_id) {
                obj.looked_up = true;
            }
        }
        if matches!(entry.canonical, "setcam" | "setdebug" | "setenv") {
            if let Some(holder) = self.exclusive.get(entry.canonical) {
                if holder != object_id {
                    return CmdRet::FailedLock;
                }
            }
        }
        if entry.canonical == "setsphere" && host.sphere_count() >= 6 && !self.object_has(object_id, "setsphere") {
            return CmdRet::FailedLock;
        }
        if entry.option == OptionKind::Folder {
            if let Err(ret) = self.require_shared_folder(host, &cmd.option) {
                return ret;
            }
        }
        if let Err(ret) = validate_attach_or_wearable(host, entry.canonical, &cmd.option) {
            return ret;
        }
        if Self::flushes_pending_wear(entry.canonical) {
            host.flush_pending_wear();
        }
        let refcounted = matches!(
            entry.canonical,
            "sendchannel" | "sendchannel_except" | "sendim" | "recvim" | "startim" | "notify"
        );
        if !refcounted && self.object_has_exact(object_id, &cmd.behaviour, &cmd.option, strict) {
            return CmdRet::SuccessDuplicate;
        }
        if entry.canonical == "notify" {
            let (channel, filter) = match parse_notify(&cmd.option) {
                Ok(value) => value,
                Err(ret) => return ret,
            };
            self.notify.push(NotifyListen {
                object_id: object_id.to_string(),
                channel,
                filter,
            });
        }
        if matches!(entry.canonical, "recvim" | "sendim" | "startim") {
            if let Some((min, max)) = parse_im_distance(&cmd.option) {
                self.im_limits
                    .entry(entry.canonical.to_string())
                    .or_default()
                    .push((object_id.to_string(), min, max));
            }
        }
        self.apply_add_locks(host, object_id, entry.canonical, &cmd.option);
        if let Some(value) = modifier_value(entry.canonical, &cmd.option) {
            self.modifiers
                .entry(entry.canonical.to_string())
                .or_default()
                .push((object_id.to_string(), value));
        }
        if let Some((key, value)) = camzoom_fov(entry.canonical, &cmd.option) {
            self.modifiers
                .entry(key.to_string())
                .or_default()
                .push((object_id.to_string(), value));
        }
        let looked_up = host.object_exists(object_id);
        let state = self.objects.entry(object_id.to_string()).or_default();
        if looked_up {
            state.looked_up = true;
        }
        state
            .commands
            .push(HeldCommand {
                raw: status_token(cmd),
                behaviour: cmd.behaviour.clone(),
                option: cmd.option.clone(),
                canonical: entry.canonical.to_string(),
                strict,
            });
        if matches!(entry.canonical, "setcam" | "setdebug" | "setenv") {
            self.exclusive
                .insert(entry.canonical.to_string(), object_id.to_string());
        }
        if entry.canonical == "setoverlay" {
            host.overlay_create(object_id);
        }
        if entry.canonical == "setsphere" && !host.sphere_create(object_id) {
            return CmdRet::FailedLock;
        }
        if entry.canonical == "fly" && host.is_flying() {
            host.set_flying(false);
        }
        CmdRet::Success
    }

    fn remove_restriction<H: Host>(
        &mut self,
        host: &mut H,
        object_id: &str,
        cmd: &Command,
        entry: &DictEntry,
    ) -> CmdRet {
        let held = self.objects.get(object_id).is_some_and(|obj| {
            obj.commands.iter().any(|held| {
                held.option == cmd.option
                    && held.strict == cmd.strict
                    && (held.behaviour == cmd.behaviour || held.canonical == entry.canonical)
            })
        });
        if !held {
            return CmdRet::SuccessUnset;
        }
        if entry.canonical == "setenv" && self.settings.no_set_env {
            return CmdRet::FailedDisabled;
        }
        if entry.option == OptionKind::Folder {
            if let Err(ret) = self.require_shared_folder(host, &cmd.option) {
                return ret;
            }
        }
        if let Err(ret) = validate_attach_or_wearable(host, entry.canonical, &cmd.option) {
            return ret;
        }
        if Self::flushes_pending_wear(entry.canonical) {
            host.flush_pending_wear();
        }
        let Some(obj) = self.objects.get_mut(object_id) else {
            return CmdRet::SuccessUnset;
        };
        let Some(idx) = obj.commands.iter().position(|held| {
            held.option == cmd.option
                && held.strict == cmd.strict
                && (held.behaviour == cmd.behaviour || held.canonical == entry.canonical)
        }) else {
            return CmdRet::SuccessUnset;
        };
        obj.commands.remove(idx);
        if obj.commands.is_empty() {
            self.objects.remove(object_id);
        }
        if entry.canonical == "notify" {
            if let Ok((channel, filter)) = parse_notify(&cmd.option) {
                self.notify.retain(|n| !(n.object_id == object_id && n.channel == channel && n.filter == filter));
            }
        }
        if matches!(entry.canonical, "recvim" | "sendim" | "startim") {
            if let Some((min, max)) = parse_im_distance(&cmd.option) {
                if let Some(values) = self.im_limits.get_mut(entry.canonical) {
                    if let Some(idx) = values.iter().position(|(id, held_min, held_max)| {
                        id == object_id && *held_min == min && *held_max == max
                    }) {
                        values.remove(idx);
                    }
                }
            }
        }
        self.apply_remove_locks(host, object_id, entry.canonical, &cmd.option);
        if self.objects.get(object_id).map(|obj| obj.commands.is_empty()).unwrap_or(true) {
            self.locks.clear_issuer(object_id);
        }
        if let Some((key, value)) = camzoom_fov(entry.canonical, &cmd.option) {
            if let Some(values) = self.modifiers.get_mut(key) {
                if let Some(idx) = values
                    .iter()
                    .position(|(id, held)| id == object_id && *held == value)
                {
                    values.remove(idx);
                }
            }
        }
        if let Some(values) = self.modifiers.get_mut(entry.canonical) {
            if let Some(idx) = values.iter().position(|(id, _)| id == object_id) {
                values.remove(idx);
            }
            if values.is_empty() {
                self.modifiers.remove(entry.canonical);
            }
        }
        if !self.has(entry.canonical) {
            self.exclusive.remove(entry.canonical);
        }
        if entry.canonical == "setoverlay" {
            host.overlay_remove(object_id);
        }
        if entry.canonical == "setsphere" {
            host.sphere_remove(object_id);
        }
        CmdRet::Success
    }

    fn process_clear<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command) -> CmdRet {
        let filter = cmd.param.clone();
        let held: Vec<HeldCommand> = self
            .objects
            .get(object_id)
            .map(|obj| obj.commands.clone())
            .unwrap_or_default();
        for item in held {
            if filter.is_empty() || item.raw.contains(&filter) {
                let unlock = if item.option.is_empty() {
                    format!("{}=y", item.behaviour)
                } else {
                    format!("{}:{}=y", item.behaviour, item.option)
                };
                let _ = self.process_one(host, object_id, &unlock, false);
            }
        }
        CmdRet::Success
    }

    fn force<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command, entry: &DictEntry) -> CmdRet {
        match entry.canonical {
            "unsit" => {
                if self.has_except("unsit", object_id) {
                    return CmdRet::FailedLock;
                }
                host.unsit();
                CmdRet::Success
            }
            "sit" => {
                if !is_uuid(&cmd.option) {
                    return CmdRet::FailedOption;
                }
                if self.has("sit") || (host.is_sitting() && (self.has("unsit") || self.has("standtp"))) {
                    return CmdRet::FailedLock;
                }
                if cmd.option == NULL_UUID {
                    return self.force_ground_sit(host, object_id);
                }
                if !host.sit_target_exists(&cmd.option) {
                    return CmdRet::FailedOption;
                }
                host.sit(&cmd.option);
                CmdRet::Success
            }
            "sitground" => self.force_ground_sit(host, object_id),
            "fly" => {
                let start = if cmd.option.is_empty() {
                    true
                } else if matches!(cmd.option.as_str(), "1" | "true") {
                    true
                } else if matches!(cmd.option.as_str(), "0" | "false") {
                    false
                } else {
                    return CmdRet::FailedOption;
                };
                if start && self.has_except("fly", object_id) {
                    return CmdRet::FailedLock;
                }
                host.set_flying(start);
                CmdRet::Success
            }
            "detachme" => {
                if !cmd.option.is_empty() {
                    return CmdRet::FailedOption;
                }
                host.detach_object(object_id);
                CmdRet::Success
            }
            "adjustheight" => self.adjust_height(host, cmd),
            "setgroup" => self.force_set_group(host, object_id, cmd),
            "tpto" => {
                if self.has_except("tploc", object_id) || !self.can_stand_except(host, object_id) {
                    return CmdRet::FailedLock;
                }
                self.tpto(host, cmd)
            }
            "setcam_focus" => {
                if cmd.option.is_empty() {
                    return CmdRet::FailedOption;
                }
                if self.has_except("setcam", object_id) {
                    return CmdRet::FailedLock;
                }
                host.set_camera_focus(&cmd.option);
                CmdRet::Success
            }
            "setcam_eyeoffset" => {
                if !self.can_change_camera_preset(object_id) {
                    return CmdRet::FailedLock;
                }
                host.set_eye_offset(&cmd.option);
                CmdRet::Success
            }
            "setcam_eyeoffsetscale" => {
                if !self.can_change_camera_preset(object_id) {
                    return CmdRet::FailedLock;
                }
                let Ok(v) = cmd.option.parse::<f32>() else {
                    return CmdRet::FailedOption;
                };
                host.set_eye_offset_scale(v);
                CmdRet::Success
            }
            "setcam_focusoffset" => {
                if !self.can_change_camera_preset(object_id) {
                    return CmdRet::FailedLock;
                }
                host.set_focus_offset(&cmd.option);
                CmdRet::Success
            }
            "setcam_fov" => {
                let fov = if cmd.option.is_empty() {
                    1.047
                } else if let Ok(v) = cmd.option.parse::<f32>() {
                    v
                } else {
                    return CmdRet::FailedOption;
                };
                if !self.can_change_camera_fov(object_id) {
                    return CmdRet::FailedLock;
                }
                let mut fov = fov;
                if let Some((min, max)) = self.camera_fov_limits() {
                    fov = fov.clamp(min, max);
                }
                host.set_camera_fov(fov);
                CmdRet::Success
            }
            "setcam_mode" => {
                let mode = if cmd.option.is_empty() { "reset" } else { cmd.option.as_str() };
                if !matches!(mode, "mouselook" | "thirdperson" | "reset") {
                    return CmdRet::FailedOption;
                }
                host.set_camera_mode(mode);
                CmdRet::Success
            }
            "setoverlay_tween" => {
                if !self.objects.contains_key(object_id) {
                    return CmdRet::FailedNoBehaviour;
                }
                if !host.overlay_exists(object_id) {
                    return CmdRet::FailedLock;
                }
                let parts: Vec<&str> = cmd.option.split(';').collect();
                if parts.len() != 3 {
                    return CmdRet::FailedOption;
                }
                let Ok(duration) = parts[2].parse::<f32>() else {
                    return CmdRet::FailedOption;
                };
                host.overlay_tween(
                    object_id,
                    if parts[0].is_empty() { None } else { Some(parts[0]) },
                    if parts[1].is_empty() { None } else { Some(parts[1]) },
                    duration,
                );
                CmdRet::Success
            }
            "attach" | "attachall" | "attachover" | "attachallover" | "attachthis" | "attachallthis"
            | "attachthisover" | "attachallthisover" => self.force_wear(host, object_id, cmd, entry.canonical),
            "detach" | "detachall" | "detachthis" | "detachallthis" | "remattach" => {
                self.force_detach(host, object_id, cmd, entry.canonical)
            }
            "remoutfit" => {
                if cmd.option.is_empty() {
                    for layer in wearable_enum_order() {
                        self.force_remove_layer(host, layer);
                    }
                    return CmdRet::Success;
                }
                if host
                    .shared_root()
                    .and_then(|root| find_folder_clone(&root, &cmd.option))
                    .is_some()
                {
                    self.force_detach_folder(host, &cmd.option, false);
                    return CmdRet::Success;
                }
                if !wearable_layers().contains(&cmd.option.as_str()) {
                    return CmdRet::FailedOption;
                }
                self.force_remove_layer(host, &cmd.option);
                CmdRet::Success
            }
            _ => CmdRet::FailedParam,
        }
    }

    fn force_wear<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command, canonical: &str) -> CmdRet {
        if cmd.option.is_empty() {
            return CmdRet::FailedOption;
        }
        if Self::object_context_pending(host, object_id, canonical) {
            return CmdRet::SuccessDelayed;
        }
        let replace = !canonical.contains("over") || canonical.contains("orreplace");
        let subtree = canonical.contains("all");
        let paths = match self.resolve_force_folders(host, object_id, cmd, canonical) {
            Ok(paths) => paths,
            Err(ret) => return ret,
        };
        if !self.settings.enable_shared_wear && canonical.contains("this") {
            return CmdRet::FailedDisabled;
        }
        for path in paths {
            let mut folder_replace = replace;
            if let Some(folder) = host.shared_root().and_then(|root| find_folder_clone(&root, &path)) {
                if let Some(prefixed) = self.folder_wear_replace(&folder.name) {
                    folder_replace = prefixed;
                }
            }
            self.wear_allowed_items(host, &path, folder_replace, subtree);
        }
        CmdRet::Success
    }

    fn resolve_force_folders<H: Host>(
        &self,
        host: &H,
        object_id: &str,
        cmd: &Command,
        canonical: &str,
    ) -> Result<Vec<String>, CmdRet> {
        if canonical.contains("this") {
            let folders = host.object_folders(object_id);
            if folders.is_empty() {
                return Ok(vec![self.resolve_force_folder(host, object_id, cmd, canonical)?]);
            }
            let mut paths = Vec::new();
            for folder in folders {
                let path = format!("{folder}/{}", cmd.option);
                if self.require_shared_folder(host, &path).is_ok() {
                    paths.push(path);
                } else {
                    paths.push(self.resolve_force_folder(host, object_id, cmd, canonical)?);
                }
            }
            return Ok(paths);
        }
        Ok(vec![self.resolve_force_folder(host, object_id, cmd, canonical)?])
    }

    fn wear_allowed_items<H: Host>(&self, host: &mut H, path: &str, replace: bool, subtree: bool) {
        let Some(root) = host.shared_root() else {
            return;
        };
        let Some(folder) = find_folder_clone(&root, path) else {
            return;
        };
        let mut items = Vec::new();
        collect_force_wear_items(&folder, replace, subtree, &mut items);
        let mut seen_layers = HashSet::new();
        for (item, folder_replace) in items {
            let mut item_replace = self
                .folder_wear_replace(&item.folder)
                .unwrap_or(folder_replace);
            if let Some(layer) = &item.layer {
                if !seen_layers.insert(layer.clone()) {
                    item_replace = false;
                }
            }
            let allowed = if item_replace {
                self.can_replace_item(
                    host,
                    &item.folder,
                    item.layer.as_deref(),
                    item.point.as_deref(),
                    item.shared,
                )
            } else {
                self.can_wear_item(
                    &item.folder,
                    item.layer.as_deref(),
                    item.point.as_deref(),
                    item.shared,
                )
            };
            if allowed {
                host.wear_item(&item, item_replace);
            }
        }
    }

    fn force_detach<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command, canonical: &str) -> CmdRet {
        if Self::object_context_pending(host, object_id, canonical) {
            return CmdRet::SuccessDelayed;
        }
        if cmd.option.is_empty() {
            for point in host.attachment_points() {
                self.force_detach_point(host, &point);
            }
            return CmdRet::Success;
        }
        if host.attachment_points().iter().any(|p| p == &cmd.option) {
            self.force_detach_point(host, &cmd.option);
        } else if matches!(cmd.option.as_str(), "head" | "torso" | "arms" | "legs" | "hud") {
            for point in host.attachment_points() {
                if host.attachment_group(&point) == Some(cmd.option.as_str()) {
                    self.force_detach_point(host, &point);
                }
            }
        } else if is_uuid(&cmd.option) {
            if let Some(item) = host
                .worn_items()
                .into_iter()
                .find(|item| item.object_id.as_deref() == Some(cmd.option.as_str()))
            {
                self.force_detach_item(host, &item);
            }
        } else if canonical.contains("this") || host.shared_root().and_then(|root| find_folder_clone(&root, &cmd.option)).is_some() {
            let paths = match self.resolve_force_folders(host, object_id, cmd, canonical) {
                Ok(paths) => paths,
                Err(ret) => return ret,
            };
            for path in paths {
                self.force_detach_folder(host, &path, canonical.contains("all"));
            }
        } else {
            return CmdRet::FailedOption;
        }
        CmdRet::Success
    }

    fn force_ground_sit<H: Host>(&mut self, host: &mut H, object_id: &str) -> CmdRet {
        if self.has_except("sit", object_id)
            || (host.is_sitting() && self.has_except("unsit", object_id))
        {
            return CmdRet::FailedLock;
        }
        if host.sitting_on().is_some() {
            host.unsit();
            self.pending_ground_sit = true;
        } else if !host.is_sitting() {
            host.sit_ground();
            self.pending_ground_sit = false;
        }
        CmdRet::Success
    }

    fn force_detach_point<H: Host>(&self, host: &mut H, point: &str) {
        for item in host.worn_on_point(point) {
            self.force_detach_item(host, &item);
        }
    }

    fn force_detach_folder<H: Host>(&self, host: &mut H, path: &str, subtree: bool) {
        let worn = host.worn_items();
        for item in worn {
            let folder_match = item.folder.eq_ignore_ascii_case(path)
                || (subtree && item.folder.to_ascii_lowercase().starts_with(&format!("{}/", path.to_ascii_lowercase())));
            if folder_match {
                self.force_detach_item(host, &item);
            }
        }
    }

    fn force_detach_item<H: Host>(&self, host: &mut H, item: &crate::host::WornItem) {
        if item.nostrip {
            return;
        }
        if !self.can_unwear_item(
            &item.folder,
            item.layer.as_deref(),
            item.point.as_deref(),
            item.shared,
            item.nostrip,
        ) {
            return;
        }
        if let Some(object_id) = &item.object_id {
            let root = host.object_root(object_id);
            if !self.locks.can_detach_object(&root, item.point.as_deref()) {
                return;
            }
            host.detach_object(object_id);
        } else {
            host.remove_worn_item(item);
        }
    }

    fn force_remove_layer<H: Host>(&self, host: &mut H, layer: &str) {
        if is_body_part(layer) {
            return;
        }
        for item in host.worn_items() {
            if item.layer.as_deref() == Some(layer) {
                self.force_detach_item(host, &item);
            }
        }
    }

    fn force_detachable<H: Host>(&self, host: &H, item: &crate::host::WornItem) -> bool {
        if item.nostrip {
            return false;
        }
        if !self.can_unwear_item(
            &item.folder,
            item.layer.as_deref(),
            item.point.as_deref(),
            item.shared,
            item.nostrip,
        ) {
            return false;
        }
        if let Some(object_id) = &item.object_id {
            let root = host.object_root(object_id);
            if !self.locks.can_detach_object(&root, item.point.as_deref()) {
                return false;
            }
        }
        true
    }

    fn force_removable_layer<H: Host>(&self, host: &H, layer: &str) -> bool {
        if is_body_part(layer) {
            return false;
        }
        host.worn_items()
            .iter()
            .any(|item| item.layer.as_deref() == Some(layer) && self.force_detachable(host, item))
    }

    fn can_wear_layer_now<H: Host>(&self, host: &H, layer: &str) -> bool {
        if !self.locks.can_wear_layer(layer) {
            return false;
        }
        let locked_worn = host.worn_items().iter().any(|item| {
            item.layer.as_deref() == Some(layer)
                && (!self.locks.can_remove_layer(layer)
                    || !self.locks.folder_allows(&item.folder, false, item.shared))
        });
        !locked_worn || host.can_add_wearable(layer)
    }

    fn object_context_pending<H: Host>(host: &H, object_id: &str, canonical: &str) -> bool {
        canonical.contains("this") && host.object_folder(object_id).is_none() && !host.inventory_ready()
    }

    fn resolve_force_folder<H: Host>(
        &self,
        host: &H,
        object_id: &str,
        cmd: &Command,
        canonical: &str,
    ) -> Result<String, CmdRet> {
        let mut path = cmd.option.clone();
        if canonical.contains("this") {
            if let Some(folder) = host.object_folder(object_id) {
                path = format!("{folder}/{}", cmd.option);
                if self.require_shared_folder(host, &path).is_err() {
                    path = cmd.option.clone();
                }
            }
        }
        self.require_shared_folder(host, &path)?;
        Ok(path)
    }

    fn require_shared_folder<H: Host>(&self, host: &H, path: &str) -> Result<(), CmdRet> {
        let Some(root) = host.shared_root() else {
            return Err(CmdRet::FailedNoSharedRoot);
        };
        if path.is_empty() || find_folder_clone(&root, path).is_none() {
            return Err(CmdRet::FailedOption);
        }
        Ok(())
    }

    fn flushes_pending_wear(canonical: &str) -> bool {
        matches!(
            canonical,
            "addattach" | "remattach" | "detach" | "addoutfit" | "remoutfit"
        )
    }

    fn adjust_height<H: Host>(&self, host: &mut H, cmd: &Command) -> CmdRet {
        if cmd.option.is_empty() {
            return CmdRet::FailedOption;
        }
        if !host.hover_available() {
            return CmdRet::FailedDisabled;
        }
        let parts: Vec<&str> = cmd.option.split(';').collect();
        let meters = if parts.len() == 1 {
            let Ok(cm) = parts[0].parse::<f32>() else {
                return CmdRet::FailedOption;
            };
            cm / 100.0
        } else if parts.len() == 2 || parts.len() == 3 {
            let Ok(reference) = parts[0].parse::<f32>() else {
                return CmdRet::FailedOption;
            };
            let Ok(scale) = parts[1].parse::<f32>() else {
                return CmdRet::FailedOption;
            };
            let offset = if parts.len() == 3 {
                parts[2].parse::<f32>().unwrap_or(0.0)
            } else {
                0.0
            };
            (reference - host.pelvis_to_foot()) * scale + offset
        } else {
            return CmdRet::FailedOption;
        };
        host.set_hover_m(meters.clamp(MIN_HOVER_Z, MAX_HOVER_Z));
        CmdRet::Success
    }

    fn force_set_group<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command) -> CmdRet {
        if self.has_except("setgroup", object_id) {
            return CmdRet::FailedLock;
        }
        let parts: Vec<&str> = cmd.option.split(';').collect();
        if parts.is_empty() || parts.len() > 2 || parts[0].is_empty() {
            return CmdRet::FailedOption;
        }
        let target = parts[0];
        let resolved = if target.eq_ignore_ascii_case("none") {
            Some("none".to_string())
        } else if is_uuid(target) {
            if target == NULL_UUID || host.groups().iter().any(|(id, _)| id.eq_ignore_ascii_case(target)) {
                Some(target.to_string())
            } else {
                None
            }
        } else {
            let mut found = None;
            for (id, name) in host.groups() {
                if name.to_ascii_lowercase().starts_with(&target.to_ascii_lowercase()) {
                    let exact = name.len() == target.len();
                    found = Some(id);
                    if exact {
                        break;
                    }
                }
            }
            found
        };
        let Some(group) = resolved else {
            return CmdRet::FailedOption;
        };
        if !self.check_group_throttle(host, object_id) {
            return CmdRet::FailedThrottled;
        }
        let ok = if parts.len() == 2 {
            host.set_group_role(&group, parts[1])
        } else {
            host.set_group(&group)
        };
        if ok {
            CmdRet::Success
        } else {
            CmdRet::FailedOption
        }
    }

    fn check_group_throttle<H: Host>(&mut self, host: &H, object_id: &str) -> bool {
        let now = host.now_secs();
        if now >= self.group_throttle_until {
            self.group_throttle_until = now + SETGROUP_THROTTLE_SECS;
            self.group_throttle_owner = None;
            return true;
        }
        if self.group_throttle_owner.is_none() && self.object_has(object_id, "setgroup") {
            self.group_throttle_owner = Some(object_id.to_string());
            self.group_throttle_until = now + SETGROUP_THROTTLE_SECS;
            return true;
        }
        false
    }

    fn tpto<H: Host>(&self, host: &mut H, cmd: &Command) -> CmdRet {
        if cmd.option.is_empty() {
            return CmdRet::FailedOption;
        }
        let mut look = None;
        let dest = if let Some((left, angle)) = cmd.option.split_once(';') {
            look = angle.parse::<f32>().ok();
            if look.is_none() {
                return CmdRet::FailedOption;
            }
            left
        } else {
            cmd.option.as_str()
        };
        let parts: Vec<&str> = dest.split('/').collect();
        if parts.len() == 3 {
            let (Ok(x), Ok(y), Ok(z)) = (parts[0].parse(), parts[1].parse(), parts[2].parse()) else {
                return CmdRet::FailedOption;
            };
            host.teleport_global(x, y, z, look);
            CmdRet::Success
        } else if parts.len() == 4 {
            let (Ok(x), Ok(y), Ok(z)) = (parts[1].parse(), parts[2].parse(), parts[3].parse()) else {
                return CmdRet::FailedOption;
            };
            host.teleport_region(parts[0], x, y, z, look);
            CmdRet::Success
        } else {
            CmdRet::FailedOption
        }
    }

    fn reply<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command, entry: &DictEntry) -> CmdRet {
        let channel: i32 = match cmd.param.parse() {
            Ok(ch) => ch,
            Err(_) => return CmdRet::FailedParam,
        };
        if !is_valid_reply_channel(channel, host.is_console_object(object_id)) {
            return CmdRet::FailedParam;
        }
        let (text, ret) = self.reply_text(host, object_id, cmd, entry);
        let (text, ret) = if matches!(entry.canonical, "getattach" | "getoutfit") {
            self.reply_worn_query(host, object_id, cmd, entry)
        } else {
            (text, ret)
        };
        self.send_reply_channel(host, channel, &text);
        ret
    }

    fn reply_text<H: Host>(&self, host: &H, object_id: &str, cmd: &Command, entry: &DictEntry) -> (String, CmdRet) {
        match entry.canonical {
            "version" => (version_string(true, host.is_compatibility_object(object_id)), CmdRet::Success),
            "versionnew" => (version_string(false, host.is_compatibility_object(object_id)), CmdRet::Success),
            "versionnum" => {
                if cmd.option.is_empty() {
                    (version_num(host.is_compatibility_object(object_id)), CmdRet::Success)
                } else if cmd.option == "impl" {
                    (version_impl_num(), CmdRet::Success)
                } else {
                    (String::new(), CmdRet::Success)
                }
            }
            "getcommand" => {
                let mut parts = cmd.option.split(';');
                let filter = parts.next().unwrap_or("");
                let kind = parts.next().unwrap_or("any");
                let sep = parts.next().unwrap_or(";");
                let param_type = match kind {
                    "" | "any" => None,
                    "add" => Some(ParamType::Add),
                    "force" => Some(ParamType::Force),
                    "reply" => Some(ParamType::Reply),
                    _ => return (String::new(), CmdRet::FailedOption),
                };
                (
                    getcommand_list(
                        &self.entries,
                        filter,
                        param_type,
                        if sep.is_empty() { ";" } else { sep },
                    ),
                    CmdRet::Success,
                )
            }
            "getstatus" => (self.status_for(object_id, &cmd.option), CmdRet::Success),
            "getstatusall" => {
                let (filter, sep) = parse_status_option(&cmd.option);
                (self.status_all(&filter, &sep), CmdRet::Success)
            }
            "getsitid" => (
                if !host.is_sitting() {
                    NULL_UUID.to_string()
                } else if let Some(seat) = host.sitting_on() {
                    host.object_root(&seat)
                } else {
                    host.agent_id().to_string()
                },
                CmdRet::Success,
            ),
            "getgroup" => (host.active_group(), CmdRet::Success),
            "getheightoffset" => {
                if !cmd.option.is_empty() {
                    return (String::new(), CmdRet::FailedOption);
                }
                (format!("{:.2}", host.hover_m() * 100.0), CmdRet::Success)
            }
            "getattach" => self.reply_getattach(host, cmd),
            "getoutfit" => self.reply_getoutfit(host, cmd),
            "getinv" => self.reply_getinv(host, cmd, false),
            "getinvworn" => self.reply_getinvworn(host, cmd),
            "findfolder" => {
                if cmd.option.is_empty() {
                    (String::new(), CmdRet::FailedOption)
                } else {
                    let found = find_shared_folders(host, &cmd.option);
                    let best = found.into_iter().max_by_key(|path| path.matches('/').count());
                    (best.unwrap_or_default(), CmdRet::Success)
                }
            }
            "findfolders" if cmd.option.is_empty() => (String::new(), CmdRet::FailedOption),
            "findfolders" => (find_shared_folders(host, &cmd.option).join(","), CmdRet::Success),
            "getpath" | "getpathnew" => {
                self.reply_getpath(host, object_id, &cmd.option, entry.canonical == "getpathnew")
            }
            "getcam_fov" => (format!("{:.3}", host.camera_fov()), CmdRet::Success),
            "getcam_avdist" => (format!("{:.3}", host.camera_distance()), CmdRet::Success),
            "getcam_avdistmin" | "getcam_fovmin" | "getcam_avdistmax" | "getcam_fovmax" => {
                let key = format!("set{}", &entry.canonical[3..]);
                (
                    self.combined_modifier(&key)
                        .map(|v| format!("{v:.3}"))
                        .unwrap_or_default(),
                    CmdRet::Success,
                )
            }
            "getcam_textures" => (
                self.texture_modifier().unwrap_or_default(),
                CmdRet::Success,
            ),
            "getattachnames" => (
                self.attach_names(host, &cmd.option, |_engine, host, point| {
                    !host.worn_on_point(point).is_empty()
                }),
                CmdRet::Success,
            ),
            "getaddattachnames" => (
                self.attach_names(host, &cmd.option, |engine, _host, point| {
                    engine.locks.can_attach_point(point)
                }),
                CmdRet::Success,
            ),
            "getremattachnames" => (
                self.attach_names(host, &cmd.option, |engine, host, point| {
                    host.worn_on_point(point)
                        .iter()
                        .any(|item| engine.force_detachable(host, item))
                }),
                CmdRet::Success,
            ),
            "getoutfitnames" | "getaddoutfitnames" | "getremoutfitnames" => {
                if !cmd.option.is_empty() {
                    (String::new(), CmdRet::FailedOption)
                } else {
                    (
                        wearable_enum_order()
                            .into_iter()
                            .filter(|layer| match entry.canonical {
                                "getoutfitnames" => host.worn_layer(layer),
                                "getaddoutfitnames" => self.can_wear_layer_now(host, layer),
                                _ => self.force_removable_layer(host, layer),
                            })
                            .collect::<Vec<_>>()
                            .join(","),
                        CmdRet::Success,
                    )
                }
            }
            _ => (String::new(), CmdRet::Success),
        }
    }

    fn attach_names<H, F>(&self, host: &H, option: &str, mut keep: F) -> String
    where
        H: Host,
        F: FnMut(&Self, &H, &str) -> bool,
    {
        let group = match option {
            "" => None,
            "head" | "torso" | "arms" | "legs" | "hud" => Some(option),
            _ => None,
        };
        host.attachment_points()
            .into_iter()
            .filter(|point| group.map(|g| host.attachment_group(point) == Some(g)).unwrap_or(true))
            .filter(|point| keep(self, host, point))
            .collect::<Vec<_>>()
            .join(",")
    }

    fn point_shown_worn<H: Host>(&self, host: &H, object_id: &str, point: &str) -> bool {
        if host.worn_on_point(point).is_empty() {
            return false;
        }
        if !self.settings.hide_locked_attach {
            return true;
        }
        host.worn_on_point(point).iter().any(|item| {
            if item.nostrip {
                return false;
            }
            let unlocked = item
                .object_id
                .as_deref()
                .map(|id| self.can_force_detach_object(id, Some(point), object_id))
                .unwrap_or_else(|| self.locks.can_detach_point(point));
            unlocked
                && self.can_unwear_item(
                    &item.folder,
                    item.layer.as_deref(),
                    item.point.as_deref(),
                    item.shared,
                    item.nostrip,
                )
        })
    }

    fn can_force_detach_object(&self, object_id: &str, point: Option<&str>, issuer: &str) -> bool {
        if let Some(holders) = self.locks.attach_objects.get(object_id) {
            if holders.iter().any(|holder| holder != issuer) {
                return false;
            }
        }
        point.map(|p| self.locks.can_detach_point(p)).unwrap_or(true)
    }

    fn layer_shown_worn<H: Host>(&self, host: &H, object_id: &str, layer: &str) -> bool {
        if !host.worn_layer(layer) {
            return false;
        }
        if matches!(layer, "skin" | "eyes" | "hair" | "shape") {
            return true;
        }
        if !self.settings.hide_locked_layers {
            return true;
        }
        self.locks.can_remove_layer(layer) || self.object_has(object_id, "remoutfit")
    }

    fn reply_getattach<H: Host>(&self, host: &H, cmd: &Command) -> (String, CmdRet) {
        let points = host.attachment_points();
        let issuer = "";
        if cmd.option.is_empty() {
            let mut bits = String::from("0");
            for point in points {
                bits.push(if self.point_shown_worn(host, issuer, &point) {
                    '1'
                } else {
                    '0'
                });
            }
            (bits, CmdRet::Success)
        } else if points.iter().any(|p| p == &cmd.option) {
            (
                if self.point_shown_worn(host, issuer, &cmd.option) {
                    "1".into()
                } else {
                    "0".into()
                },
                CmdRet::Success,
            )
        } else {
            (String::new(), CmdRet::FailedOption)
        }
    }

    fn reply_getoutfit<H: Host>(&self, host: &H, cmd: &Command) -> (String, CmdRet) {
        if cmd.option.is_empty() {
            (
                wearable_layers()
                    .iter()
                    .map(|layer| {
                        if self.layer_shown_worn(host, "", layer) {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect(),
                CmdRet::Success,
            )
        } else if wearable_layers().contains(&cmd.option.as_str()) {
            (
                if self.layer_shown_worn(host, "", &cmd.option) {
                    "1"
                } else {
                    "0"
                }
                .into(),
                CmdRet::Success,
            )
        } else {
            (String::new(), CmdRet::FailedOption)
        }
    }

    fn reply_getinv<H: Host>(&self, host: &H, cmd: &Command, _worn: bool) -> (String, CmdRet) {
        let Some(root) = host.shared_root() else {
            return (String::new(), CmdRet::FailedNoSharedRoot);
        };
        let folder = if cmd.option.is_empty() {
            root
        } else {
            match find_folder_clone(&root, &cmd.option) {
                Some(f) => f,
                None => return (String::new(), CmdRet::FailedOption),
            }
        };
        let names: Vec<String> = folder
            .children
            .iter()
            .filter(|child| {
                !child.folded && !child.name.starts_with('.') && !child.name.contains('/')
            })
            .map(|child| child.name.clone())
            .collect();
        (names.join(","), CmdRet::Success)
    }

    fn reply_getinvworn<H: Host>(&self, host: &H, cmd: &Command) -> (String, CmdRet) {
        let Some(root) = host.shared_root() else {
            return (String::new(), CmdRet::FailedNoSharedRoot);
        };
        let folder = if cmd.option.is_empty() {
            root
        } else {
            match find_folder_clone(&root, &cmd.option) {
                Some(f) => f,
                None => return (String::new(), CmdRet::FailedOption),
            }
        };
        let mut reply = format!("|{}", wear_code(host, &folder));
        let mut nested = Vec::new();
        collect_invworn_folders(&folder, &mut nested);
        nested.sort_by(|a, b| a.id.cmp(&b.id));
        for child in nested {
            reply.push_str(&format!(",{}|{}", child.name, wear_code(host, child)));
        }
        (reply, CmdRet::Success)
    }

    fn reply_getpath<H: Host>(
        &self,
        host: &H,
        object_id: &str,
        option: &str,
        newer: bool,
    ) -> (String, CmdRet) {
        let item_ids = match getpath_item_ids(host, object_id, option) {
            Ok(ids) => ids,
            Err(ret) => return (String::new(), ret),
        };
        let Some(root) = host.shared_root() else {
            return (String::new(), CmdRet::Success);
        };
        let mut paths = Vec::new();
        for id in item_ids {
            if let Some(path) = shared_path_of_item(&root, host, &id) {
                paths.push(path);
            }
        }
        if paths.is_empty() {
            return (String::new(), CmdRet::Success);
        }
        if newer {
            (paths.join(","), CmdRet::Success)
        } else {
            (paths[0].clone(), CmdRet::Success)
        }
    }

    fn reply_worn_query<H: Host>(
        &self,
        host: &H,
        object_id: &str,
        cmd: &Command,
        entry: &DictEntry,
    ) -> (String, CmdRet) {
        if entry.canonical == "getattach" {
            let points = host.attachment_points();
            if cmd.option.is_empty() {
                let mut bits = String::from("0");
                for point in points {
                    bits.push(if self.point_shown_worn(host, object_id, &point) {
                        '1'
                    } else {
                        '0'
                    });
                }
                (bits, CmdRet::Success)
            } else if points.iter().any(|p| p == &cmd.option) {
                (
                    if self.point_shown_worn(host, object_id, &cmd.option) {
                        "1".into()
                    } else {
                        "0".into()
                    },
                    CmdRet::Success,
                )
            } else {
                (String::new(), CmdRet::FailedOption)
            }
        } else if cmd.option.is_empty() {
            (
                wearable_layers()
                    .iter()
                    .map(|layer| {
                        if self.layer_shown_worn(host, object_id, layer) {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect(),
                CmdRet::Success,
            )
        } else if wearable_layers().contains(&cmd.option.as_str()) {
            (
                if self.layer_shown_worn(host, object_id, &cmd.option) {
                    "1"
                } else {
                    "0"
                }
                .into(),
                CmdRet::Success,
            )
        } else {
            (String::new(), CmdRet::FailedOption)
        }
    }

    fn status_for(&self, object_id: &str, option: &str) -> String {
        let (filter, sep) = parse_status_option(option);
        let Some(obj) = self.objects.get(object_id) else {
            return String::new();
        };
        let mut out = String::new();
        for cmd in &obj.commands {
            if filter.is_empty() || cmd.raw.contains(&filter) {
                out.push_str(&sep);
                out.push_str(&cmd.raw);
            }
        }
        out
    }

    fn status_all(&self, filter: &str, sep: &str) -> String {
        let mut out = String::new();
        for obj in self.objects.values() {
            for cmd in &obj.commands {
                if filter.is_empty() || cmd.raw.contains(filter) {
                    out.push_str(sep);
                    out.push_str(&cmd.raw);
                }
            }
        }
        out
    }

    fn behaviour_dump<H: Host>(&self, host: &H, exceptions_only: bool) -> String {
        let mut out = format!("{}\n", version_string(false, false));
        for (object_id, obj) in &self.objects {
            let mut lines = Vec::new();
            for cmd in &obj.commands {
                let is_exception = Self::shown_as_exception(cmd);
                if exceptions_only != is_exception {
                    continue;
                }
                let mut line = format!(" -> {}", cmd.raw);
                if is_uuid(&cmd.option) {
                    if let Some(name) = host.lookup_name(&cmd.option) {
                        if name != cmd.option {
                            line.push_str(&format!(" [{name}]"));
                        }
                    }
                }
                lines.push(line);
            }
            out.push('\n');
            out.push_str(&host.object_name(object_id));
            out.push_str(":\n");
            if !lines.is_empty() {
                out.push_str(&lines.join("\n"));
                out.push('\n');
            }
        }
        out
    }

    fn shown_as_exception(cmd: &HeldCommand) -> bool {
        !cmd.option.is_empty()
            && matches!(
                cmd.canonical.as_str(),
                "recvchat"
                    | "recvemote"
                    | "sendim"
                    | "recvim"
                    | "startim"
                    | "tplure"
                    | "tprequest"
                    | "accepttp"
                    | "accepttprequest"
                    | "shownames"
                    | "shownametags"
            )
    }

    fn send_reply<H: Host>(&self, host: &mut H, object_id: &str, cmd: &Command, text: &str, ret: CmdRet) -> CmdRet {
        let Ok(channel) = cmd.param.parse::<i32>() else {
            return CmdRet::FailedParam;
        };
        if !is_valid_reply_channel(channel, host.is_console_object(object_id)) {
            return CmdRet::FailedParam;
        }
        self.send_reply_channel(host, channel, text);
        ret
    }

    fn fail_reply<H: Host>(&self, host: &mut H, object_id: &str, cmd: &Command, ret: CmdRet) -> CmdRet {
        let _ = self.send_reply(host, object_id, cmd, "", ret);
        ret
    }

    fn send_reply_channel<H: Host>(&self, host: &mut H, channel: i32, text: &str) {
        if channel > 0 {
            host.send_reply(channel, &truncate_reply(text));
        } else {
            host.send_reply(channel, text);
        }
    }

    fn emit_notify<H: Host>(&self, host: &mut H, cmd: &Command) {
        let token = if cmd.param_type == ParamType::Clear {
            if cmd.option.is_empty() && (cmd.param.is_empty() || cmd.param == "clear") {
                "/clear".to_string()
            } else {
                format!("/clear:{}", if cmd.option.is_empty() { &cmd.param } else { &cmd.option })
            }
        } else {
            format!("/{}={}", status_token(cmd), cmd.param)
        };
        let head = token.split('=').next().unwrap_or(&token);
        for listen in &self.notify {
            if listen.filter.is_empty() || head.to_ascii_lowercase().contains(&listen.filter) {
                host.send_notify(listen.channel, &token);
            }
        }
    }

    fn object_has(&self, object_id: &str, canonical: &str) -> bool {
        self.objects
            .get(object_id)
            .map(|obj| obj.commands.iter().any(|cmd| cmd.canonical == canonical))
            .unwrap_or(false)
    }

    fn object_has_exact(&self, object_id: &str, behaviour: &str, option: &str, strict: bool) -> bool {
        self.objects
            .get(object_id)
            .map(|obj| {
                obj.commands.iter().any(|cmd| {
                    cmd.behaviour == behaviour && cmd.option == option && cmd.strict == strict
                })
            })
            .unwrap_or(false)
    }

    fn command_matches(cmd: &HeldCommand, behaviour: &str) -> bool {
        cmd.canonical == behaviour || cmd.behaviour == behaviour
    }

    fn is_exception_only(behaviour: &str) -> bool {
        matches!(
            behaviour,
            "editobj"
                | "touchthis"
                | "recvchatfrom"
                | "recvemotefrom"
                | "recvimfrom"
                | "sendimto"
                | "startimto"
                | "sendchannel_except"
        )
    }

    fn is_exception_command(cmd: &HeldCommand) -> bool {
        if cmd.option.is_empty() {
            return false;
        }
        if Self::is_exception_only(&cmd.canonical) {
            return true;
        }
        if matches!(cmd.canonical.as_str(), "sendchannel" | "redirchat" | "rediremote") {
            return cmd.option.parse::<i32>().is_ok();
        }
        if matches!(
            cmd.canonical.as_str(),
            "shownametags" | "recvim" | "sendim" | "startim"
        ) {
            return is_uuid(&cmd.option);
        }
        is_uuid(&cmd.option)
    }

    fn counts_as_has(cmd: &HeldCommand) -> bool {
        if matches!(cmd.canonical.as_str(), "redirchat" | "rediremote") {
            return true;
        }
        if Self::is_exception_command(cmd) {
            return Self::is_exception_only(&cmd.canonical);
        }
        true
    }

    fn is_permissive(&self, behaviour: &str) -> bool {
        if !self.behaviour_is_strict(behaviour) {
            return true;
        }
        !(self.has("permissive") || self.has_strict_restriction(behaviour))
    }

    fn has_strict_restriction(&self, behaviour: &str) -> bool {
        self.objects.values().any(|obj| {
            obj.commands.iter().any(|cmd| {
                Self::command_matches(cmd, behaviour) && Self::counts_as_has(cmd) && cmd.strict
            })
        })
    }

    fn behaviour_is_strict(&self, behaviour: &str) -> bool {
        self.entries.iter().any(|entry| {
            entry.canonical == behaviour && entry.flags.contains(BhvrFlags::STRICT)
        })
    }

    fn is_exception(&self, behaviour: &str, value: &str) -> bool {
        let strict_check = self.has(behaviour) && !self.is_permissive(behaviour);
        let mut holders = Vec::new();
        if strict_check {
            let strict_only = !self.has("permissive");
            for (id, obj) in &self.objects {
                if obj.commands.iter().any(|cmd| {
                    Self::command_matches(cmd, behaviour)
                        && Self::counts_as_has(cmd)
                        && (!strict_only || cmd.strict)
                }) {
                    holders.push(id.clone());
                }
            }
        }
        for (id, obj) in &self.objects {
            for cmd in &obj.commands {
                if Self::command_matches(cmd, behaviour)
                    && Self::is_exception_command(cmd)
                    && cmd.option == value
                {
                    if !strict_check {
                        return true;
                    }
                    holders.retain(|holder| holder != id);
                    if holders.is_empty() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn modifier_min(&self, key: &str, default: f32) -> f32 {
        self.combined_modifier(key).unwrap_or(default)
    }

    pub fn combined_modifier(&self, key: &str) -> Option<f32> {
        let values = self.modifiers.get(key)?;
        if values.is_empty() {
            return None;
        }
        let holder = if key.starts_with("setcam_") {
            self.exclusive.get("setcam")
        } else {
            None
        };
        let nums: Vec<f32> = values
            .iter()
            .filter(|(id, _)| holder.map(|owner| owner == id).unwrap_or(true))
            .map(|(_, v)| *v)
            .collect();
        if nums.is_empty() {
            return None;
        }
        Some(match key {
            "setcam_avdist" | "setcam_avdistmin" | "setcam_origindistmin" | "setcam_fovmin" => {
                nums.into_iter().fold(f32::NEG_INFINITY, f32::max)
            }
            "setcam_avdistmax" | "setcam_origindistmax" | "setcam_fovmax" => {
                nums.into_iter().fold(f32::INFINITY, f32::min)
            }
            _ => nums.into_iter().fold(f32::INFINITY, f32::min),
        })
    }

    fn texture_modifier(&self) -> Option<String> {
        let holder = self.exclusive.get("setcam");
        self.objects.iter().find_map(|(id, obj)| {
            if holder.map(|owner| owner != id).unwrap_or(false) {
                return None;
            }
            obj.commands.iter().find_map(|cmd| {
                if cmd.canonical == "setcam_textures" && !cmd.option.is_empty() {
                    Some(cmd.option.clone())
                } else {
                    None
                }
            })
        })
    }

    fn apply_add_locks<H: Host>(&mut self, host: &H, object_id: &str, canonical: &str, option: &str) {
        match canonical {
            "detach" if option.is_empty() => {
                if host.object_kind(object_id) == ObjectKind::OwnAttach {
                    self.locks
                        .add_attach_object(&host.object_root(object_id), object_id);
                }
            }
            "detach" | "remattach" if !option.is_empty() => {
                self.locks.add_attach_point(option, object_id, LockMask::Both);
            }
            "addattach" if option.is_empty() => {
                for point in host.attachment_points() {
                    self.locks.add_attach_point(&point, object_id, LockMask::Add);
                }
            }
            "addattach" => self.locks.add_attach_point(option, object_id, LockMask::Add),
            "addoutfit" if option.is_empty() => {
                for layer in wearable_layers() {
                    self.locks.add_wearable(layer, object_id, LockMask::Add);
                }
            }
            "addoutfit" => self.locks.add_wearable(option, object_id, LockMask::Add),
            "remoutfit" if option.is_empty() => {
                for layer in wearable_layers() {
                    self.locks.add_wearable(layer, object_id, LockMask::Remove);
                }
            }
            "remoutfit" => self.locks.add_wearable(option, object_id, LockMask::Remove),
            "attachthis" | "attachallthis" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: option.to_string(),
                subtree: canonical.contains("all"),
                mask: LockMask::Add,
                allow: false,
            }),
            "detachthis" | "detachallthis" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: option.to_string(),
                subtree: canonical.contains("all"),
                mask: LockMask::Remove,
                allow: false,
            }),
            "attachthis_except" | "attachallthis_except" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: option.to_string(),
                subtree: canonical.contains("all"),
                mask: LockMask::Add,
                allow: true,
            }),
            "detachthis_except" | "detachallthis_except" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: option.to_string(),
                subtree: canonical.contains("all"),
                mask: LockMask::Remove,
                allow: true,
            }),
            "sharedwear" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: String::new(),
                subtree: true,
                mask: LockMask::Add,
                allow: false,
            }),
            "sharedunwear" => self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: String::new(),
                subtree: true,
                mask: LockMask::Remove,
                allow: false,
            }),
            "unsharedwear" => {
                self.locks.add_folder(FolderLock {
                    issuer: object_id.to_string(),
                    path: "__root__".into(),
                    subtree: true,
                    mask: LockMask::Add,
                    allow: false,
                });
                self.locks.add_folder(FolderLock {
                    issuer: object_id.to_string(),
                    path: String::new(),
                    subtree: true,
                    mask: LockMask::Add,
                    allow: true,
                });
            }
            "unsharedunwear" => {
                self.locks.add_folder(FolderLock {
                    issuer: object_id.to_string(),
                    path: "__root__".into(),
                    subtree: true,
                    mask: LockMask::Remove,
                    allow: false,
                });
                self.locks.add_folder(FolderLock {
                    issuer: object_id.to_string(),
                    path: String::new(),
                    subtree: true,
                    mask: LockMask::Remove,
                    allow: true,
                });
            }
            _ => {}
        }
        if matches!(canonical, "attachthis_except" | "attachallthis_except") {
            self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: String::new(),
                subtree: true,
                mask: LockMask::Add,
                allow: false,
            });
        }
        if matches!(canonical, "detachthis_except" | "detachallthis_except") {
            self.locks.add_folder(FolderLock {
                issuer: object_id.to_string(),
                path: String::new(),
                subtree: true,
                mask: LockMask::Remove,
                allow: false,
            });
        }
    }

    fn apply_remove_locks<H: Host>(&mut self, host: &H, object_id: &str, canonical: &str, option: &str) {
        match canonical {
            "detach" if option.is_empty() => self
                .locks
                .remove_attach_object(&host.object_root(object_id), object_id),
            "detach" | "remattach" if !option.is_empty() => {
                self.locks.remove_attach_point(option, object_id, LockMask::Both);
            }
            "addattach" if option.is_empty() => {
                for point in host.attachment_points() {
                    self.locks.remove_attach_point(&point, object_id, LockMask::Add);
                }
            }
            "addattach" => self.locks.remove_attach_point(option, object_id, LockMask::Add),
            "addoutfit" if option.is_empty() => {
                for layer in wearable_layers() {
                    self.locks.remove_wearable(layer, object_id, LockMask::Add);
                }
            }
            "addoutfit" => self.locks.remove_wearable(option, object_id, LockMask::Add),
            "remoutfit" if option.is_empty() => {
                for layer in wearable_layers() {
                    self.locks.remove_wearable(layer, object_id, LockMask::Remove);
                }
            }
            "remoutfit" => self.locks.remove_wearable(option, object_id, LockMask::Remove),
            "attachthis" | "attachallthis" => {
                self.locks.remove_folder(object_id, option, LockMask::Add, false)
            }
            "detachthis" | "detachallthis" => {
                self.locks.remove_folder(object_id, option, LockMask::Remove, false)
            }
            "attachthis_except" | "attachallthis_except" => {
                self.locks.remove_folder(object_id, option, LockMask::Add, true);
                self.locks.remove_folder(object_id, "", LockMask::Add, false);
            }
            "detachthis_except" | "detachallthis_except" => {
                self.locks.remove_folder(object_id, option, LockMask::Remove, true);
                self.locks.remove_folder(object_id, "", LockMask::Remove, false);
            }
            "sharedwear" => self.locks.remove_folder(object_id, "", LockMask::Add, false),
            "sharedunwear" => self.locks.remove_folder(object_id, "", LockMask::Remove, false),
            "unsharedwear" => {
                self.locks.remove_folder(object_id, "__root__", LockMask::Add, false);
                self.locks.remove_folder(object_id, "", LockMask::Add, true);
            }
            "unsharedunwear" => {
                self.locks.remove_folder(object_id, "__root__", LockMask::Remove, false);
                self.locks.remove_folder(object_id, "", LockMask::Remove, true);
            }
            _ => {}
        }
    }

    fn im_distance_allows<H: Host>(&self, host: &H, behaviour: &str, avatar_id: &str) -> bool {
        let Some(limits) = self.im_limits.get(behaviour) else {
            return false;
        };
        if limits.is_empty() {
            return false;
        }
        let dist = host.distance_to_avatar(avatar_id).unwrap_or(f32::MAX);
        limits.iter().all(|(_, min, max)| {
            let max = max.unwrap_or(f32::MAX);
            *min < max && dist >= *min && dist <= max
        })
    }
}

fn modifier_value(canonical: &str, option: &str) -> Option<f32> {
    if option.is_empty() {
        return match canonical {
            "fartouch" | "sittp" | "tplocal" => Some(1.5),
            _ => None,
        };
    }
    if matches!(
        canonical,
        "fartouch"
            | "sittp"
            | "tplocal"
            | "shownametags"
            | "sendchannel"
            | "setcam_avdist"
            | "setcam_avdistmin"
            | "setcam_avdistmax"
            | "setcam_origindistmin"
            | "setcam_origindistmax"
            | "setcam_fovmin"
            | "setcam_fovmax"
            | "setcam_eyeoffsetscale"
            | "camzoommin"
            | "camzoommax"
    ) {
        return option.parse().ok();
    }
    None
}

fn status_token(cmd: &Command) -> String {
    if cmd.option.is_empty() {
        cmd.behaviour.clone()
    } else {
        format!("{}:{}", cmd.behaviour, cmd.option)
    }
}

fn camzoom_fov(canonical: &str, option: &str) -> Option<(&'static str, f32)> {
    let mult = if option.is_empty() {
        1.0
    } else {
        option.parse().ok()?
    };
    if mult == 0.0 {
        return None;
    }
    match canonical {
        "camzoommin" => Some(("setcam_fovmin", DEFAULT_FIELD_OF_VIEW / mult)),
        "camzoommax" => Some(("setcam_fovmax", DEFAULT_FIELD_OF_VIEW / mult)),
        _ => None,
    }
}

fn collect_force_wear_items(
    folder: &crate::host::Folder,
    replace: bool,
    subtree: bool,
    out: &mut Vec<(crate::host::WornItem, bool)>,
) {
    for item in &folder.items {
        out.push((item.clone(), replace));
    }
    for child in &folder.children {
        if child.folded {
            collect_force_wear_items(child, replace, false, out);
            continue;
        }
        if child.name.starts_with('.') {
            continue;
        }
        if subtree {
            collect_force_wear_items(child, replace, true, out);
        }
    }
}

fn parse_im_distance(option: &str) -> Option<(f32, Option<f32>)> {
    if option.is_empty() || is_uuid(option) {
        return None;
    }
    let mut parts = option.split(';');
    let min = parts.next()?.parse().ok()?;
    let max = match parts.next() {
        Some(value) => Some(value.parse().ok()?),
        None => None,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((min, max))
}

fn parse_notify(option: &str) -> Result<(i32, String), CmdRet> {
    let mut parts = option.split(';');
    let channel: i32 = parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or(CmdRet::FailedOption)?;
    if channel <= 0 || channel == crate::types::DEBUG_CHANNEL {
        return Err(CmdRet::FailedOption);
    }
    let filter = parts.next().unwrap_or("").to_string();
    if parts.next().is_some() {
        return Err(CmdRet::FailedOption);
    }
    Ok((channel, filter))
}

fn parse_status_option(option: &str) -> (String, String) {
    if option.is_empty() {
        return (String::new(), "/".into());
    }
    let mut parts = option.splitn(2, ';');
    let filter = parts.next().unwrap_or("").to_string();
    let sep = parts.next().unwrap_or("/");
    (
        filter,
        if sep.is_empty() { "/".into() } else { sep.to_string() },
    )
}

fn validate_option(entry: &DictEntry, option: &str, param_type: ParamType) -> Result<(), CmdRet> {
    match entry.option {
        OptionKind::None if !option.is_empty() && param_type != ParamType::Force => {
            Err(CmdRet::FailedOption)
        }
        OptionKind::Exception if option.is_empty() => Err(CmdRet::FailedOption),
        OptionKind::Exception if entry.canonical == "sendchannel_except" => {
            let Ok(channel) = option.parse::<i32>() else {
                return Err(CmdRet::FailedOption);
            };
            if channel <= 0 {
                Err(CmdRet::FailedOption)
            } else {
                Ok(())
            }
        }
        OptionKind::Exception
            if matches!(
                entry.canonical,
                "editobj" | "touchthis" | "recvchatfrom" | "recvemotefrom" | "recvimfrom" | "sendimto" | "startimto"
            ) && !is_uuid(option) =>
        {
            Err(CmdRet::FailedOption)
        }
        OptionKind::Modifier if option.is_empty() && param_type != ParamType::Force => {
            Err(CmdRet::FailedOption)
        }
        OptionKind::Modifier
            if !option.is_empty()
                && option.parse::<f32>().is_err()
                && !option.starts_with('<') =>
        {
            Err(CmdRet::FailedOption)
        }
        OptionKind::NoneOrModifier if !option.is_empty() => {
            if entry.canonical == "sendchannel" {
                let Ok(channel) = option.parse::<i32>() else {
                    return Err(CmdRet::FailedOption);
                };
                if channel <= 0 {
                    return Err(CmdRet::FailedOption);
                }
            } else if entry.canonical == "setcam_textures" {
                if !is_uuid(option) {
                    return Err(CmdRet::FailedOption);
                }
            } else if option.parse::<f32>().is_err() {
                return Err(CmdRet::FailedOption);
            }
            Ok(())
        }
        OptionKind::NoneOrException if !option.is_empty() => {
            if entry.canonical == "shownametags" {
                if option.parse::<f32>().is_err() && !is_uuid(option) {
                    return Err(CmdRet::FailedOption);
                }
            } else if matches!(entry.canonical, "recvim" | "sendim" | "startim") {
                if parse_im_distance(option).is_none() && !is_uuid(option) {
                    return Err(CmdRet::FailedOption);
                }
            } else if matches!(entry.canonical, "addattach" | "detach" | "remattach") {
                // Point names are checked against the host attachment list.
            } else if matches!(entry.canonical, "addoutfit" | "remoutfit") {
                if !wearable_layers().contains(&option) {
                    return Err(CmdRet::FailedOption);
                }
            } else if !is_uuid(option) {
                return Err(CmdRet::FailedOption);
            }
            Ok(())
        }
        OptionKind::Channel if option.is_empty() => Err(CmdRet::FailedOption),
        OptionKind::Channel => {
            let Ok(channel) = option.parse::<i32>() else {
                return Err(CmdRet::FailedOption);
            };
            if channel <= 0 || channel == crate::types::DEBUG_CHANNEL {
                Err(CmdRet::FailedOption)
            } else {
                Ok(())
            }
        }
        OptionKind::Notify => parse_notify(option).map(|_| ()),
        OptionKind::Folder
            if option.is_empty()
                && matches!(
                    param_type,
                    ParamType::Force | ParamType::Add | ParamType::Remove | ParamType::Reply
                )
                && matches!(entry.canonical, "findfolder" | "findfolders" | "attach" | "attachall" | "attachover" | "attachallover" | "attachthis" | "attachallthis" | "attachthisover" | "attachallthisover" | "detachall" | "detachthis" | "detachallthis") =>
        {
            Err(CmdRet::FailedOption)
        }
        OptionKind::Folder if option.is_empty() && matches!(param_type, ParamType::Force | ParamType::Add | ParamType::Remove) => {
            Err(CmdRet::FailedOption)
        }
        _ => Ok(()),
    }
}

fn find_folder_clone(folder: &crate::host::Folder, path: &str) -> Option<crate::host::Folder> {
    let mut current = folder.clone();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        current = find_child_folder(&current, part)?.clone();
    }
    Some(current)
}

fn find_child_folder<'a>(folder: &'a crate::host::Folder, token: &str) -> Option<&'a crate::host::Folder> {
    let token_l = token.to_ascii_lowercase();
    if let Some(exact) = folder
        .children
        .iter()
        .find(|child| child.name.eq_ignore_ascii_case(&token_l))
    {
        return Some(exact);
    }
    folder.children.iter().find(|child| {
        !child.name.starts_with('.') && child.name.to_ascii_lowercase().contains(&token_l)
    })
}

fn validate_attach_or_wearable<H: Host>(host: &H, canonical: &str, option: &str) -> Result<(), CmdRet> {
    if option.is_empty() {
        return Ok(());
    }
    if matches!(canonical, "addattach" | "detach" | "remattach") {
        let point_ok = host
            .attachment_points()
            .iter()
            .any(|point| point.eq_ignore_ascii_case(option));
        if !point_ok {
            return Err(CmdRet::FailedOption);
        }
    }
    if matches!(canonical, "addoutfit" | "remoutfit") && !wearable_layers().contains(&option) {
        return Err(CmdRet::FailedOption);
    }
    Ok(())
}

fn collect_invworn_folders<'a>(folder: &'a crate::host::Folder, out: &mut Vec<&'a crate::host::Folder>) {
    for child in &folder.children {
        if child.folded || child.name.starts_with('.') {
            continue;
        }
        out.push(child);
    }
}

fn hidden_shared_folder(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('~')
}

fn find_shared_folders<H: Host>(host: &H, criteria: &str) -> Vec<String> {
    let Some(root) = host.shared_root() else {
        return Vec::new();
    };
    let tokens: Vec<&str> = criteria.split("&&").filter(|token| !token.is_empty()).collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    collect_matching_folders(&root, "", &tokens, &mut out);
    out
}

fn collect_matching_folders(
    folder: &crate::host::Folder,
    prefix: &str,
    tokens: &[&str],
    out: &mut Vec<String>,
) {
    for child in &folder.children {
        let path = if prefix.is_empty() {
            child.name.clone()
        } else {
            format!("{prefix}/{}", child.name)
        };
        let name_l = child.name.to_ascii_lowercase();
        let matchable = !hidden_shared_folder(&child.name) && !child.name.contains('/');
        if matchable && tokens.iter().all(|token| name_l.contains(token)) {
            out.push(path.clone());
        }
        collect_matching_folders(child, &path, tokens, out);
    }
}

fn getpath_item_ids<H: Host>(host: &H, object_id: &str, option: &str) -> Result<Vec<String>, CmdRet> {
    let worn = host.worn_items();
    if option.is_empty() {
        return Ok(worn
            .into_iter()
            .filter(|item| item.object_id.as_deref() == Some(object_id))
            .map(|item| item.id)
            .collect());
    }
    if wearable_layers().contains(&option) {
        return Ok(worn
            .into_iter()
            .filter(|item| item.layer.as_deref() == Some(option))
            .map(|item| item.id)
            .collect());
    }
    if host
        .attachment_points()
        .iter()
        .any(|point| point.eq_ignore_ascii_case(option))
    {
        return Ok(worn
            .into_iter()
            .filter(|item| {
                item.point
                    .as_deref()
                    .is_some_and(|point| point.eq_ignore_ascii_case(option))
            })
            .map(|item| item.id)
            .collect());
    }
    if is_uuid(option) {
        let ids: Vec<String> = worn
            .into_iter()
            .filter(|item| {
                item.object_id
                    .as_deref()
                    .is_some_and(|id| id.eq_ignore_ascii_case(option))
            })
            .map(|item| item.id)
            .collect();
        if ids.is_empty() {
            return Err(CmdRet::FailedOption);
        }
        return Ok(ids);
    }
    Err(CmdRet::FailedOption)
}

fn shared_path_of_item<H: Host>(root: &crate::host::Folder, host: &H, item_id: &str) -> Option<String> {
    if let Some(path) = host.path_of_item(item_id, true) {
        if !path.is_empty() {
            return Some(path);
        }
    }
    find_item_path(root, item_id, "")
}

fn find_item_path(folder: &crate::host::Folder, item_id: &str, prefix: &str) -> Option<String> {
    if folder.items.iter().any(|item| item.id == item_id) {
        return Some(prefix.to_string());
    }
    for child in &folder.children {
        let path = if prefix.is_empty() {
            child.name.clone()
        } else {
            format!("{prefix}/{}", child.name)
        };
        if child.folded {
            if child.items.iter().any(|item| item.id == item_id) {
                return Some(prefix.to_string());
            }
            if let Some(found) = find_item_path(child, item_id, prefix) {
                return Some(found);
            }
        } else if let Some(found) = find_item_path(child, item_id, &path) {
            return Some(found);
        }
    }
    None
}

fn wear_code<H: Host>(host: &H, folder: &crate::host::Folder) -> String {
    let mut direct_items = folder.items.clone();
    for child in &folder.children {
        if child.folded {
            direct_items.extend(child.items.clone());
        }
    }
    let direct = folder_wear_digit(host, &direct_items);
    let nested = {
        let mut items = Vec::new();
        fn collect(folder: &crate::host::Folder, items: &mut Vec<crate::host::WornItem>) {
            for child in &folder.children {
                if child.folded {
                    collect(child, items);
                    continue;
                }
                if child.name.starts_with('.') {
                    continue;
                }
                items.extend(child.items.clone());
                collect(child, items);
            }
        }
        collect(folder, &mut items);
        folder_wear_digit(host, &items)
    };
    format!("{direct}{nested}")
}

fn folder_wear_digit<H: Host>(host: &H, items: &[crate::host::WornItem]) -> char {
    if items.is_empty() {
        return '0';
    }
    let worn = items
        .iter()
        .filter(|item| {
            if item.gesture {
                host.gesture_active(&item.id)
            } else {
                host.worn_items().iter().any(|worn| worn.id == item.id)
            }
        })
        .count();
    if worn == 0 {
        '1'
    } else if worn == items.len() {
        '3'
    } else {
        '2'
    }
}

impl From<CmdRet> for Result<(), CmdRet> {
    fn from(value: CmdRet) -> Self {
        if value.is_success() {
            Ok(())
        } else {
            Err(value)
        }
    }
}

impl Engine {
    pub fn can_recv_chat(&self, sender: &str) -> bool {
        if self.has("recvchatfrom") && self.is_exception("recvchatfrom", sender) {
            return false;
        }
        if self.has("recvchat") && !self.is_exception("recvchat", sender) {
            return false;
        }
        true
    }

    pub fn can_recv_emote(&self, sender: &str) -> bool {
        if self.has("recvemotefrom") && self.is_exception("recvemotefrom", sender) {
            return false;
        }
        if self.has("recvemote") && !self.is_exception("recvemote", sender) {
            return false;
        }
        true
    }

    pub fn can_recv_im<H: Host>(&self, host: &H, sender: &str) -> bool {
        if self.has("recvimfrom") && self.is_exception("recvimfrom", sender) {
            return false;
        }
        if self.has("recvim")
            && !self.is_exception("recvim", sender)
            && !self.im_distance_allows(host, "recvim", sender)
        {
            return false;
        }
        true
    }

    pub fn can_send_chat(&self) -> bool {
        !self.has("sendchat")
    }

    pub fn filter_chat(&self, text: &str, filter_emote: bool) -> (String, bool) {
        if text.is_empty() {
            return (String::new(), false);
        }
        let mut filtered = text.to_string();
        let mut hide = false;
        if Self::is_emote(text) {
            if filter_emote {
                if text.chars().any(|ch| "\"()*=^_?~".contains(ch))
                    || text.contains(" -")
                    || text.contains("- ")
                    || text.contains("''")
                {
                    hide = true;
                } else if !self.has("emote") {
                    let cut = text
                        .chars()
                        .position(|ch| ch == '.')
                        .filter(|idx| *idx > 0 && *idx < 20)
                        .map(|idx| idx + 1)
                        .unwrap_or(20);
                    filtered = text.chars().take(cut).collect();
                }
            }
        } else if text.starts_with('/') {
            hide = text.chars().count() > 7;
        } else if !self.settings.can_ooc
            || text.len() < 4
            || !text.starts_with("((")
            || !text.ends_with("))")
        {
            hide = true;
        }
        if hide {
            filtered = if self.settings.show_ellipsis {
                "...".into()
            } else {
                String::new()
            };
        }
        (filtered, hide)
    }

    pub fn should_redir_chat(&self, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        if Self::is_emote(text) {
            return self.has("rediremote");
        }
        self.has("redirchat") && self.filter_chat(text, false).1
    }

    fn is_emote(text: &str) -> bool {
        text.len() > 4 && (text.starts_with("/me ") || text.starts_with("/me'"))
    }

    pub fn can_send_channel(&self, channel: i32) -> bool {
        if channel == 0 {
            return self.can_send_chat();
        }
        let blocked = self.has("sendchannel") && !self.is_channel_exception("sendchannel", channel);
        let except_only = self.has("sendchannel_except") && self.is_channel_exception("sendchannel_except", channel);
        !blocked && !except_only
    }

    pub fn can_start_im<H: Host>(&self, host: &H, recipient: &str) -> bool {
        self.can_start_im_now(host, recipient, false)
    }

    pub fn can_start_im_now<H: Host>(&self, host: &H, recipient: &str, ignore_open: bool) -> bool {
        if !ignore_open && host.has_open_session(recipient) {
            return true;
        }
        if self.has("startimto") && self.is_exception("startimto", recipient) {
            return false;
        }
        if self.has("startim")
            && !self.is_exception("startim", recipient)
            && !self.im_distance_allows(host, "startim", recipient)
        {
            return false;
        }
        true
    }

    pub fn can_send_im<H: Host>(&self, host: &H, recipient: &str) -> bool {
        self.can_send_im_now(host, recipient)
    }

    pub fn can_send_im_now<H: Host>(&self, host: &H, recipient: &str) -> bool {
        if self.has("sendimto") && self.is_exception("sendimto", recipient) {
            return false;
        }
        if self.has("sendim")
            && !self.is_exception("sendim", recipient)
            && !self.im_distance_allows(host, "sendim", recipient)
        {
            return false;
        }
        true
    }

    pub fn can_touch<H: Host>(&self, host: &H, object_id: &str) -> bool {
        self.can_touch_at(host, object_id, [0.0, 0.0, 0.0])
    }

    pub fn can_touch_at<H: Host>(&self, host: &H, object_id: &str, offset: [f32; 3]) -> bool {
        let root = host.object_root(object_id);
        let kind = host.object_kind(&root);
        if kind != ObjectKind::Hud && self.has("touchall") {
            return false;
        }
        if self.has("touchthis") && self.is_exception("touchthis", &root) {
            return false;
        }
        let mut allowed = match kind {
            ObjectKind::Hud => !self.has("touchhud") || self.is_exception("touchhud", &root),
            ObjectKind::World | ObjectKind::Avatar => {
                (!self.has("touchworld") || self.is_exception("touchworld", &root))
                    && self.far_touch_allows_at(host, object_id, offset, true)
            }
            ObjectKind::OtherAttach => {
                let wearer = host.object_owner(&root).unwrap_or_default();
                ((!self.has("touchattach") && !self.has("touchattachother"))
                    || self.is_exception("touchattach", &root)
                    || self.is_exception("touchattach", &wearer))
                    && !(self.has("touchattachother") && self.is_exception("touchattachother", &wearer))
                    && self.far_touch_allows_at(host, object_id, offset, true)
            }
            ObjectKind::OwnAttach => {
                (!self.has("touchattach") || self.is_exception("touchattach", &root))
                    && (!self.has("touchattachself") || self.is_exception("touchattach", &root))
            }
        };
        if !allowed && self.has("touchme") && self.object_root_has(host, &root, "touchme") {
            allowed = true;
        }
        allowed
    }

    pub fn touch_this_ignores_click<H: Host>(&self, host: &H, object_id: &str) -> bool {
        if !self.settings.touch_this_ignore_clicks || !self.has("touchthis") {
            return false;
        }
        let root = host.object_root(object_id);
        if host.object_kind(&root) == ObjectKind::Avatar {
            return false;
        }
        self.is_exception("touchthis", &root)
            && !(self.has("touchme") && self.object_root_has(host, &root, "touchme"))
    }

    fn far_touch_allows_at<H: Host>(&self, host: &H, object_id: &str, offset: [f32; 3], inclusive: bool) -> bool {
        if !self.has("fartouch") {
            return true;
        }
        let limit = self.modifier_min("fartouch", 1.5);
        let distance = host.distance_to_object_at(object_id, offset);
        if inclusive {
            distance <= limit
        } else {
            distance < limit
        }
    }

    fn object_root_has<H: Host>(&self, host: &H, root: &str, behaviour: &str) -> bool {
        self.objects.iter().any(|(id, obj)| {
            host.object_root(id) == root
                && obj
                    .commands
                    .iter()
                    .any(|cmd| Self::command_matches(cmd, behaviour) && Self::counts_as_has(cmd))
        })
    }

    pub fn can_edit<H: Host>(&self, host: &H, object_id: &str) -> bool {
        let root = host.object_root(object_id);
        if self.has("edit") && !self.is_exception("edit", &root) {
            return false;
        }
        if self.has("editobj") && self.is_exception("editobj", &root) {
            return false;
        }
        match host.object_kind(&root) {
            ObjectKind::OwnAttach | ObjectKind::OtherAttach | ObjectKind::Hud => !self.has("editattach"),
            _ => !self.has("editworld"),
        }
    }

    pub fn can_interact<H: Host>(&self, host: &H, object_id: &str) -> bool {
        self.can_interact_at(host, object_id, [0.0, 0.0, 0.0])
    }

    pub fn can_interact_at<H: Host>(&self, host: &H, object_id: &str, offset: [f32; 3]) -> bool {
        let hud = host.object_kind(object_id) == ObjectKind::Hud;
        (hud || !self.has("interact")) && (hud || self.far_touch_allows_at(host, object_id, offset, true))
    }

    pub fn can_show_hover_text<H: Host>(&self, host: &H, object_id: &str) -> bool {
        let kind = host.object_kind(object_id);
        !(self.has("showhovertextall")
            || (self.has("showhovertextworld") && kind != ObjectKind::Hud)
            || (self.has("showhovertexthud") && kind == ObjectKind::Hud)
            || (self.has("showhovertext") && self.is_exception("showhovertext", object_id)))
    }

    pub fn chat_volume(&self, volume: ChatVolume) -> ChatVolume {
        let mut chat = volume;
        if matches!(chat, ChatVolume::Shout | ChatVolume::Normal) && self.has("chatnormal") {
            chat = ChatVolume::Whisper;
        } else if chat == ChatVolume::Shout && self.has("chatshout") {
            chat = ChatVolume::Normal;
        } else if chat == ChatVolume::Whisper && self.has("chatwhisper") {
            chat = ChatVolume::Normal;
        }
        chat
    }

    pub fn can_show_name(&self, avatar_id: &str, agent_id: &str) -> bool {
        self.can_show_name_in(crate::host::ShowNameContext::Default, avatar_id, agent_id)
    }

    pub fn can_show_name_in(
        &self,
        context: crate::host::ShowNameContext,
        avatar_id: &str,
        agent_id: &str,
    ) -> bool {
        if !self.has("shownames") {
            return true;
        }
        match context {
            crate::host::ShowNameContext::Default
            | crate::host::ShowNameContext::TeleportOffer
            | crate::host::ShowNameContext::TeleportRequest => {
                avatar_id == agent_id || self.is_exception("shownames", avatar_id)
            }
            crate::host::ShowNameContext::Other => false,
        }
    }

    pub fn can_stand<H: Host>(&self, host: &H) -> bool {
        !self.has("unsit") || !host.is_sitting()
    }

    fn can_stand_except<H: Host>(&self, host: &H, object_id: &str) -> bool {
        !self.has_except("unsit", object_id) || !host.is_sitting()
    }

    pub fn can_sit_now<H: Host>(&self, host: &H) -> bool {
        self.can_sit_object(host, None)
    }

    pub fn can_sit_object<H: Host>(&self, host: &H, object_id: Option<&str>) -> bool {
        self.can_sit_object_at(host, object_id, [0.0, 0.0, 0.0])
    }

    pub fn can_sit_object_at<H: Host>(&self, host: &H, object_id: Option<&str>, offset: [f32; 3]) -> bool {
        if self.has("sit") {
            return false;
        }
        if host.is_sitting() && (self.has("unsit") || self.has("standtp")) {
            return false;
        }
        if let Some(object_id) = object_id {
            let distance = host.distance_to_object_at(object_id, offset);
            if self.has("sittp") && distance >= self.modifier_min("sittp", 1.5) {
                return false;
            }
            if self.has("fartouch") && distance >= self.modifier_min("fartouch", 1.5) {
                return false;
            }
        }
        true
    }

    pub fn can_ground_sit<H: Host>(&self, host: &H) -> bool {
        !self.has("sit") && self.can_stand(host)
    }

    pub fn can_jump_now(&self) -> bool {
        !self.has("jump")
    }

    pub fn can_fly_now(&self) -> bool {
        !self.has("fly")
    }

    pub fn can_alwaysrun(&self) -> bool {
        !self.has("alwaysrun")
    }

    pub fn can_temprun(&self) -> bool {
        !self.has("temprun")
    }

    pub fn can_show_self(&self) -> bool {
        !self.has("showself")
    }

    pub fn can_show_self_head(&self) -> bool {
        !self.has("showselfhead")
    }

    pub fn can_teleport_location<H: Host>(&self, host: &H) -> bool {
        !self.has("tploc") && self.can_stand(host)
    }

    pub fn can_teleport_landmark<H: Host>(&self, host: &H) -> bool {
        !self.has("tplm") && self.can_stand(host)
    }

    pub fn can_teleport_local<H: Host>(&self, host: &H, distance: f32) -> bool {
        if !self.can_stand(host) {
            return false;
        }
        if self.has("sittp") && distance >= self.modifier_min("sittp", 1.5) {
            return false;
        }
        if self.has("tplocal")
            && distance >= self.modifier_min("tplocal", 1.5).min(crate::types::TPLOCAL_DEFAULT)
        {
            return false;
        }
        true
    }

    pub fn can_accept_tp_offer<H: Host>(&self, host: &H, sender: &str) -> bool {
        (!self.has("tplure") || self.is_exception("tplure", sender)) && self.can_stand(host)
    }

    pub fn can_accept_tp_request(&self, sender: &str) -> bool {
        !self.has("tprequest") || self.is_exception("tprequest", sender)
    }

    pub fn auto_accept_tp(&self, sender: &str) -> bool {
        self.has("accepttp") || self.is_exception("accepttp", sender)
    }

    pub fn auto_accept_tp_request(&self, sender: &str) -> bool {
        self.has("accepttprequest") || self.is_exception("accepttprequest", sender)
    }

    pub fn can_show_location(&self) -> bool {
        !self.has("showloc")
    }

    pub fn can_show_inventory(&self) -> bool {
        !self.has("showinv")
    }

    pub fn can_show_minimap(&self) -> bool {
        !self.has("showminimap")
    }

    pub fn can_show_world_map(&self) -> bool {
        !self.has("showworldmap")
    }

    pub fn can_show_nearby(&self) -> bool {
        !self.has("shownearby")
    }

    pub fn can_buy(&self) -> bool {
        !self.has("buy")
    }

    pub fn can_pay_avatar(&self) -> bool {
        !self.has("pay")
    }

    pub fn can_rez(&self) -> bool {
        !self.has("rez")
    }

    pub fn can_give_inventory_any(&self) -> bool {
        !self.has("share") || self.has_exception("share")
    }

    pub fn can_give_inventory(&self, avatar_id: &str) -> bool {
        !self.has("share") || self.is_exception("share", avatar_id)
    }

    pub fn can_accept_shared_offer<H: Host>(&self, host: &H) -> bool {
        !self.settings.forbid_give_to_rlv && host.shared_root().is_some()
    }

    pub fn hide_locked_inventory(&self) -> bool {
        self.settings.hide_locked_inventory
    }

    pub fn can_move_folder(&self, source: &str, dest: &str) -> bool {
        if self.folder_or_descendant_locked(source) {
            return false;
        }
        self.folder_lock_keys(source) == self.folder_lock_keys(dest)
    }

    pub fn can_paste_inventory(&self, source: &str, dest: &str) -> bool {
        self.can_move_folder(source, dest)
    }

    fn folder_lock_keys(&self, path: &str) -> Vec<(String, String, bool, bool)> {
        let mut keys: Vec<_> = self
            .locks
            .folders
            .iter()
            .filter(|lock| {
                crate::locks::folder_lock_matches_path(path, &lock.path, lock.subtree)
            })
            .map(|lock| {
                (
                    lock.issuer.clone(),
                    lock.path.clone(),
                    lock.subtree,
                    lock.allow,
                )
            })
            .collect();
        keys.sort();
        keys
    }

    fn folder_or_descendant_locked(&self, path: &str) -> bool {
        self.locks.folders.iter().any(|lock| {
            crate::locks::folder_lock_matches_path(path, &lock.path, lock.subtree)
                || path.is_empty()
                || lock.path.to_ascii_lowercase().starts_with(&format!("{}/", path.to_ascii_lowercase()))
        })
    }

    pub fn can_pay_object(&self) -> bool {
        self.can_buy()
    }

    pub fn can_build(&self) -> bool {
        !self.has("edit") || !self.has("rez")
    }

    pub fn can_preview_textures(&self) -> bool {
        self.can_view_texture()
    }

    pub fn can_send_typing_start(&self) -> bool {
        !self.has("redirchat") || self.settings.show_redirect_chat_typing
    }

    pub fn can_change_camera_fov(&self, object_id: &str) -> bool {
        !self.has("setcam") || self.object_has(object_id, "setcam")
    }

    pub fn can_change_camera_preset(&self, object_id: &str) -> bool {
        self.can_change_camera_fov(object_id)
            && !self.has("setcam_eyeoffset")
            && !self.has("setcam_eyeoffsetscale")
            && !self.has("setcam_focusoffset")
    }

    pub fn can_change_to_mouselook(&self) -> bool {
        let mouselook_blocked = if self.has("setcam") {
            self.exclusive
                .get("setcam")
                .map(|holder| self.object_has(holder, "setcam_mouselook"))
                .unwrap_or(false)
        } else {
            self.has("setcam_mouselook")
        };
        let dist_ok = self
            .combined_modifier("setcam_avdistmin")
            .map(|v| v == 0.0)
            .unwrap_or(true);
        !mouselook_blocked && dist_ok
    }

    pub fn camera_distance_limits(&self) -> Option<(f32, f32)> {
        if !self.has("setcam_avdistmin") && !self.has("setcam_avdistmax") {
            return None;
        }
        Some((
            self.combined_modifier("setcam_avdistmin").unwrap_or(0.0),
            self.combined_modifier("setcam_avdistmax").unwrap_or(f32::MAX),
        ))
    }

    pub fn camera_origin_distance_limits(&self) -> Option<(f32, f32)> {
        if !self.has("setcam_origindistmin") && !self.has("setcam_origindistmax") {
            return None;
        }
        Some((
            self.combined_modifier("setcam_origindistmin").unwrap_or(0.0),
            self.combined_modifier("setcam_origindistmax")
                .unwrap_or(f32::MAX),
        ))
    }

    pub fn camera_fov_limits(&self) -> Option<(f32, f32)> {
        if !self.has("setcam_fovmin")
            && !self.has("setcam_fovmax")
            && !self.has("camzoommin")
            && !self.has("camzoommax")
        {
            return None;
        }
        Some((
            self.combined_modifier("setcam_fovmin").unwrap_or(0.0),
            self.combined_modifier("setcam_fovmax").unwrap_or(f32::MAX),
        ))
    }

    pub fn can_play_gestures(&self) -> bool {
        !self.has("sendgesture")
    }

    pub fn can_temp_attach(&self) -> bool {
        self.settings.enable_temp_attach
    }

    pub fn can_login_last_location<H: Host>(&self, host: &H) -> bool {
        self.has("tploc") || !self.can_stand(host)
    }

    pub fn can_view_note(&self) -> bool {
        !self.has("viewnote")
    }

    pub fn can_view_script(&self) -> bool {
        !self.has("viewscript")
    }

    pub fn can_view_texture(&self) -> bool {
        !self.has("viewtexture")
    }

    pub fn can_highlight_transparent(&self) -> bool {
        !self.has("edit") && !self.has("showloc")
    }

    pub fn can_view_transparent(&self) -> bool {
        !self.has("viewtransparent")
    }

    pub fn can_view_wireframe<H: Host>(&self, host: &H) -> bool {
        !self.has("viewwireframe") && !self.has_locked_hud(host)
    }

    fn has_locked_hud<H: Host>(&self, host: &H) -> bool {
        host.attachment_points().into_iter().any(|point| {
            host.attachment_is_hud(&point)
                && host.worn_on_point(&point).iter().any(|item| {
                    item.object_id
                        .as_deref()
                        .map(|id| !self.can_detach_object(host, id, Some(&point)))
                        .unwrap_or_else(|| !self.locks.can_detach_point(&point))
                })
        })
    }

    pub fn can_change_group(&self, object_id: &str) -> bool {
        !self.has_except("setgroup", object_id)
    }

    pub fn can_change_environment(&self, object_id: &str) -> bool {
        !self.has_except("setenv", object_id)
    }

    pub fn can_change_debug(&self, object_id: &str) -> bool {
        !self.has_except("setdebug", object_id)
    }

    pub fn can_wear_item(&self, folder: &str, layer: Option<&str>, point: Option<&str>, shared: bool) -> bool {
        if let Some(layer) = layer {
            if !self.locks.can_wear_layer(layer) {
                return false;
            }
        }
        if let Some(point) = point {
            if !self.locks.can_attach_point(point) {
                return false;
            }
        }
        if shared && self.has("sharedwear") {
            return false;
        }
        if !shared && self.has("unsharedwear") {
            return false;
        }
        self.locks.folder_allows(folder, true, shared)
    }

    pub fn can_replace_item<H: Host>(
        &self,
        host: &H,
        folder: &str,
        layer: Option<&str>,
        point: Option<&str>,
        shared: bool,
    ) -> bool {
        if !self.can_wear_item(folder, layer, point, shared) {
            return false;
        }
        if let Some(layer) = layer {
            let locked_worn = host.worn_items().iter().any(|item| {
                item.layer.as_deref() == Some(layer)
                    && (!self.locks.can_remove_layer(layer)
                        || !self.locks.folder_allows(&item.folder, false, item.shared))
            });
            if locked_worn {
                return false;
            }
        }
        if self.settings.wear_replace_unlocked {
            return true;
        }
        if let Some(point) = point {
            for worn in host.worn_on_point(point) {
                if !self.can_unwear_item(
                    &worn.folder,
                    worn.layer.as_deref(),
                    worn.point.as_deref(),
                    worn.shared,
                    worn.nostrip,
                ) {
                    return false;
                }
            }
        }
        true
    }

    pub fn can_unwear_item(&self, folder: &str, layer: Option<&str>, point: Option<&str>, shared: bool, _nostrip: bool) -> bool {
        if let Some(layer) = layer {
            if !self.locks.can_remove_layer(layer) {
                return false;
            }
        }
        if let Some(point) = point {
            if !self.locks.can_detach_point(point) {
                return false;
            }
        }
        if shared && self.has("sharedunwear") {
            return false;
        }
        if !shared && self.has("unsharedunwear") {
            return false;
        }
        self.locks.folder_allows(folder, false, shared)
    }

    pub fn redir_chat_channels(&self) -> Vec<i32> {
        self.redir_channels("redirchat")
    }

    pub fn redir_emote_channels(&self) -> Vec<i32> {
        self.redir_channels("rediremote")
    }

    pub fn redir_chat_channel(&self) -> Option<i32> {
        self.redir_chat_channels().into_iter().next()
    }

    pub fn redir_emote_channel(&self) -> Option<i32> {
        self.redir_emote_channels().into_iter().next()
    }

    fn redir_channels(&self, behaviour: &str) -> Vec<i32> {
        let mut channels = Vec::new();
        for obj in self.objects.values() {
            for cmd in &obj.commands {
                if cmd.canonical == behaviour {
                    if let Ok(channel) = cmd.option.parse::<i32>() {
                        if self.can_send_channel(channel) && !channels.contains(&channel) {
                            channels.push(channel);
                        }
                    }
                }
            }
        }
        channels
    }

    fn is_channel_exception(&self, behaviour: &str, channel: i32) -> bool {
        let text = channel.to_string();
        self.is_exception(behaviour, &text)
    }

    pub fn notify_wear<H: Host>(&self, host: &mut H, layer: &str, allowed: bool) {
        self.emit_wear_notify(
            host,
            &format!(
                "worn {} {layer}",
                if allowed { "legally" } else { "illegally" }
            ),
        );
    }

    pub fn notify_takeoff<H: Host>(&self, host: &mut H, layer: &str, allowed: bool) {
        self.emit_wear_notify(
            host,
            &format!(
                "unworn {} {layer}",
                if allowed { "legally" } else { "illegally" }
            ),
        );
    }

    pub fn notify_attach<H: Host>(&self, host: &mut H, point: &str, allowed: bool) {
        self.emit_wear_notify(
            host,
            &format!(
                "attached {} {point}",
                if allowed { "legally" } else { "illegally" }
            ),
        );
    }

    pub fn notify_reattach<H: Host>(&self, host: &mut H, point: &str, allowed: bool) {
        self.emit_wear_notify(
            host,
            &format!(
                "reattached {} {point}",
                if allowed { "legally" } else { "illegally" }
            ),
        );
    }

    pub fn notify_detach<H: Host>(&self, host: &mut H, point: &str, allowed: bool) {
        self.emit_wear_notify(
            host,
            &format!(
                "detached {} {point}",
                if allowed { "legally" } else { "illegally" }
            ),
        );
    }

    pub fn notify_sit<H: Host>(&self, host: &mut H, object_id: Option<&str>, allowed: bool) {
        let text = match object_id {
            Some(id) => format!(
                "sat object {} {id}",
                if allowed { "legally" } else { "illegally" }
            ),
            None => format!(
                "sat ground {}",
                if allowed { "legally" } else { "illegally" }
            ),
        };
        self.emit_wear_notify(host, &text);
    }

    pub fn notify_stand<H: Host>(&self, host: &mut H, object_id: Option<&str>, allowed: bool) {
        let text = match object_id {
            Some(id) => format!(
                "unsat object {} {id}",
                if allowed { "legally" } else { "illegally" }
            ),
            None => format!(
                "unsat ground {}",
                if allowed { "legally" } else { "illegally" }
            ),
        };
        self.emit_wear_notify(host, &text);
    }

    fn emit_wear_notify<H: Host>(&self, host: &mut H, text: &str) {
        for listen in &self.notify {
            if listen.filter.is_empty() || text.to_ascii_lowercase().contains(&listen.filter) {
                host.send_notify(listen.channel, &format!("/{text}"));
            }
        }
    }
}
