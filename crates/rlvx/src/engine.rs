// Copyright (c) 2026 RLVx contributors
// SPDX-License-Identifier: LGPL-2.1-only
//
// Portions derived from Kitty Barnett RLVa, Copyright (c) 2009-2020,
// and from Firestorm / Linden Lab viewer sources. See LICENSE and NOTICE.
// This file was rewritten in Rust for RLVx in 2026.
//! Restriction engine: locks, exceptions, queries, and command dispatch.

use crate::dictionary::{active_entries, getcommand_list, lookup, DictEntry};
use crate::host::{debug_settings, env_settings, wearable_layers, Host, ImQueryConsent, ObjectKind};
use crate::locks::{FolderLock, LockMask, LockState};
use crate::parse::{is_valid_reply_channel, parse_command, split_ownersay};
use crate::settings::Settings;
use crate::types::{
    is_uuid, split_im, truncate_reply, version_impl_num, version_num, version_string, BhvrFlags,
    ChatVolume, CmdRet, Command, OptionKind, ParamType, IM_LIST_DENY, IM_LIST_SUFFIX,
    IM_STOP_ENDSESSION, IM_STOP_NOSESSION, NULL_UUID, SIM_ACCESS_ADULT, SIM_ACCESS_MATURE,
    SIM_ACCESS_PG,
};
use std::collections::{HashMap, HashSet};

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
    objects: HashMap<String, ObjectState>,
    blocked: HashSet<String>,
    blocked_names: Vec<String>,
    pending_ground_sit: bool,
    retained: Vec<(String, String)>,
    pending_im: Vec<(String, String)>,
    notify: Vec<NotifyListen>,
    modifiers: HashMap<String, Vec<(String, f32)>>,
    im_limits: HashMap<String, Vec<(String, f32, Option<f32>)>>,
    group_throttle: HashMap<String, f64>,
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
            objects: HashMap::new(),
            blocked: HashSet::new(),
            blocked_names: Vec::new(),
            pending_ground_sit: false,
            retained: Vec::new(),
            pending_im: Vec::new(),
            notify: Vec::new(),
            modifiers: HashMap::new(),
            im_limits: HashMap::new(),
            group_throttle: HashMap::new(),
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

    pub fn can_detach_object(&self, object_id: &str, point: Option<&str>) -> bool {
        self.locks.can_detach_object(object_id, point)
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

    pub fn on_experience_attach(&mut self, experience_id: &str, maturity: u8, object_name: &str) {
        if !self.is_allowed_experience(experience_id, maturity)
            && !self.blocked_names.iter().any(|name| name == object_name)
        {
            self.blocked_names.push(object_name.to_string());
        }
    }

    pub fn resolve_blocked_attachment<H: Host>(&mut self, host: &mut H, object_id: &str) {
        if !host.is_temp_attachment(object_id) {
            return;
        }
        let name = host.object_name(object_id);
        if let Some(idx) = self.blocked_names.iter().position(|blocked| blocked == &name) {
            self.blocked_names.remove(idx);
            self.blocked.insert(object_id.to_string());
            let _ = self.process_one(host, object_id, "clear", true);
        }
    }

    fn source_blocked<H: Host>(&self, host: &H, object_id: &str) -> bool {
        self.blocked.contains(object_id) || self.blocked_names.iter().any(|name| name == &host.object_name(object_id))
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
        let mut commands = split_ownersay(message).into_iter();
        while let Some(command) = commands.next() {
            let ret = self.process_one(host, object_id, &command, true);
            results.push(ret);
            if ret == CmdRet::SuccessDelayed {
                for rest in commands {
                    self.retained.push((object_id.to_string(), rest));
                }
                break;
            }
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
        if self.source_blocked(host, object_id)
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
                host.send_im(sender, IM_STOP_ENDSESSION);
                return true;
            }
            if !self.settings.enable_im_query || !host.enable_im_query() {
                return false;
            }
            host.send_im(sender, IM_STOP_NOSESSION);
            return true;
        }
        if !self.settings.enable_im_query || !host.enable_im_query() {
            return false;
        }
        match message {
            "@version" => {
                host.send_im(sender, &version_string(false, false));
                true
            }
            "@list" | "@except" => {
                match host.approve_im_query(sender, message) {
                    ImQueryConsent::Allow => self.send_im_query_reply(host, sender, message),
                    ImQueryConsent::Deny => host.send_im(sender, IM_LIST_DENY),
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
            host.send_im(sender, IM_LIST_DENY);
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
            } else {
                CmdRet::FailedUnknown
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
        if Self::flushes_pending_wear(entry.canonical) {
            host.flush_pending_wear();
        }
        let refcounted = matches!(
            entry.canonical,
            "sendchannel" | "sendchannel_except" | "sendim" | "recvim" | "startim" | "notify"
        );
        if !refcounted && self.object_has_exact(object_id, &cmd.behaviour, &cmd.option, strict) {
            return CmdRet::FailedDuplicate;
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
        self.objects
            .entry(object_id.to_string())
            .or_default()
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
            return CmdRet::FailedUnset;
        }
        if entry.option == OptionKind::Folder {
            if let Err(ret) = self.require_shared_folder(host, &cmd.option) {
                return ret;
            }
        }
        if Self::flushes_pending_wear(entry.canonical) {
            host.flush_pending_wear();
        }
        let Some(obj) = self.objects.get_mut(object_id) else {
            return CmdRet::FailedUnset;
        };
        let Some(idx) = obj.commands.iter().position(|held| {
            held.option == cmd.option
                && held.strict == cmd.strict
                && (held.behaviour == cmd.behaviour || held.canonical == entry.canonical)
        }) else {
            return CmdRet::FailedUnset;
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
        if let Some(values) = self.im_limits.get_mut(entry.canonical) {
            values.retain(|(id, _, _)| id != object_id);
        }
        self.apply_remove_locks(host, object_id, entry.canonical, &cmd.option);
        if self.objects.get(object_id).map(|obj| obj.commands.is_empty()).unwrap_or(true) {
            self.locks.clear_issuer(object_id);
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
        let filter = if !cmd.option.is_empty() {
            cmd.option.clone()
        } else {
            cmd.param.clone()
        };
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
                    return self.force_ground_sit(host);
                }
                if !host.sit_target_exists(&cmd.option) {
                    return CmdRet::FailedOption;
                }
                host.sit(&cmd.option);
                CmdRet::Success
            }
            "sitground" => self.force_ground_sit(host),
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
            "setgroup" => {
                if cmd.option.is_empty() {
                    return CmdRet::FailedOption;
                }
                if self.has_except("setgroup", object_id) {
                    return CmdRet::FailedLock;
                }
                if let Some(last) = self.group_throttle.get(object_id) {
                    if host.now_secs() - last < 60.0 {
                        return CmdRet::FailedDisabled;
                    }
                }
                if !host.set_group(&cmd.option) {
                    return CmdRet::FailedOption;
                }
                self.group_throttle.insert(object_id.to_string(), host.now_secs());
                CmdRet::Success
            }
            "tpto" => {
                if !self.can_teleport_location(host) {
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
                host.set_eye_offset(&cmd.option);
                CmdRet::Success
            }
            "setcam_eyeoffsetscale" => {
                let Ok(v) = cmd.option.parse::<f32>() else {
                    return CmdRet::FailedOption;
                };
                host.set_eye_offset_scale(v);
                CmdRet::Success
            }
            "setcam_focusoffset" => {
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
                let parts: Vec<&str> = cmd.option.split(';').collect();
                if parts.len() != 3 {
                    return CmdRet::FailedOption;
                }
                if !self.object_has(object_id, "setoverlay") {
                    return CmdRet::FailedNoBehaviour;
                }
                if !parts[0].is_empty() {
                    host.overlay_set(object_id, "alpha", Some(parts[0]));
                }
                if !parts[1].is_empty() {
                    host.overlay_set(object_id, "tint", Some(parts[1]));
                }
                CmdRet::Success
            }
            "attach" | "attachall" | "attachover" | "attachallover" | "attachthis" | "attachallthis"
            | "attachthisover" | "attachallthisover" => self.force_wear(host, object_id, cmd, entry.canonical),
            "detach" | "detachall" | "detachthis" | "detachallthis" | "remattach" => {
                self.force_detach(host, object_id, cmd, entry.canonical)
            }
            "remoutfit" => {
                if cmd.option.is_empty() {
                    return CmdRet::FailedOption;
                }
                if self.has_except("remoutfit", object_id) || !self.locks.can_remove_layer(&cmd.option) {
                    return CmdRet::FailedLock;
                }
                host.remove_layer(&cmd.option);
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
        let path = match self.resolve_force_folder(host, object_id, cmd, canonical) {
            Ok(path) => path,
            Err(ret) => return ret,
        };
        if !self.locks.folder_allows(&path, true, true) && !self.locks.folder_allows(&cmd.option, true, true) {
            return CmdRet::FailedLock;
        }
        if self.has("sharedwear") && self.settings.enable_shared_wear {
            return CmdRet::FailedLock;
        }
        if !self.settings.enable_shared_wear && canonical.contains("this") {
            return CmdRet::FailedDisabled;
        }
        if !self.force_wear_allowed(host, &path, subtree, replace)
            && !self.force_wear_allowed(host, &cmd.option, subtree, replace)
        {
            return CmdRet::FailedLock;
        }
        if !host.wear_folder(&path, replace, subtree) && !host.wear_folder(&cmd.option, replace, subtree) {
            return CmdRet::FailedOption;
        }
        CmdRet::Success
    }

    fn force_wear_allowed<H: Host>(&self, host: &H, path: &str, subtree: bool, replace: bool) -> bool {
        let Some(root) = host.shared_root() else {
            return false;
        };
        let Some(folder) = find_folder_clone(&root, path) else {
            return false;
        };
        let mut items = folder.items.clone();
        if subtree {
            fn collect(folder: &crate::host::Folder, items: &mut Vec<crate::host::WornItem>) {
                items.extend(folder.items.clone());
                for child in &folder.children {
                    collect(child, items);
                }
            }
            for child in &folder.children {
                collect(child, &mut items);
            }
        }
        items.iter().all(|item| {
            if replace {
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
            }
        })
    }

    fn force_detach<H: Host>(&mut self, host: &mut H, object_id: &str, cmd: &Command, canonical: &str) -> CmdRet {
        if self.has_except("detach", object_id) || self.has_except("remattach", object_id) {
            return CmdRet::FailedLock;
        }
        if cmd.option.is_empty() {
            return CmdRet::FailedOption;
        }
        if Self::object_context_pending(host, object_id, canonical) {
            return CmdRet::SuccessDelayed;
        }
        if host.attachment_points().iter().any(|p| p == &cmd.option) {
            self.force_detach_point(host, &cmd.option);
        } else {
            let path = match self.resolve_force_folder(host, object_id, cmd, canonical) {
                Ok(path) => path,
                Err(ret) => return ret,
            };
            if !self.locks.folder_allows(&path, false, true) && !self.locks.folder_allows(&cmd.option, false, true) {
                return CmdRet::FailedLock;
            }
            self.force_detach_folder(host, &path, canonical.contains("all"));
        }
        CmdRet::Success
    }

    fn force_ground_sit<H: Host>(&mut self, host: &mut H) -> CmdRet {
        if self.has("sit") || (host.is_sitting() && self.has("unsit")) {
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
            host.detach_object(object_id);
        } else if let Some(layer) = &item.layer {
            host.remove_layer(layer);
        } else if let Some(point) = &item.point {
            host.detach_point(point);
        }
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
        host.set_hover_m(meters);
        CmdRet::Success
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
                let sep = parts.next().unwrap_or("/");
                let param_type = match kind {
                    "" | "any" => None,
                    "add" => Some(ParamType::Add),
                    "force" => Some(ParamType::Force),
                    "reply" => Some(ParamType::Reply),
                    _ => return (String::new(), CmdRet::FailedOption),
                };
                (
                    getcommand_list(&self.entries, filter, param_type, if sep.is_empty() { "/" } else { sep }),
                    CmdRet::Success,
                )
            }
            "getstatus" => (self.status_for(object_id, &cmd.option), CmdRet::Success),
            "getstatusall" => {
                let (filter, sep) = parse_status_option(&cmd.option);
                (self.status_all(&filter, &sep), CmdRet::Success)
            }
            "getsitid" => (
                host.sitting_on()
                    .map(|id| host.object_root(&id))
                    .unwrap_or_else(|| NULL_UUID.to_string()),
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
                let found = host.find_shared_path(&cmd.option, false);
                (found.into_iter().next().unwrap_or_default(), CmdRet::Success)
            }
            "findfolders" => (host.find_shared_path(&cmd.option, true).join(","), CmdRet::Success),
            "getpath" | "getpathnew" => (
                host.path_of_item(&cmd.option, entry.canonical == "getpathnew")
                    .unwrap_or_default(),
                CmdRet::Success,
            ),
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
                host.attachment_points()
                    .into_iter()
                    .filter(|point| {
                        !host.worn_on_point(point).is_empty()
                            && (!self.settings.hide_locked_attach || self.locks.can_detach_point(point))
                    })
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            "getaddattachnames" => (
                host.attachment_points()
                    .into_iter()
                    .filter(|point| self.locks.can_attach_point(point))
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            "getremattachnames" => (
                host.attachment_points()
                    .into_iter()
                    .filter(|point| {
                        !host.worn_on_point(point).is_empty() && self.locks.can_detach_point(point)
                    })
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            "getoutfitnames" => (
                wearable_layers()
                    .into_iter()
                    .filter(|layer| {
                        host.worn_layer(layer)
                            && (!self.settings.hide_locked_layers || self.locks.can_remove_layer(layer))
                    })
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            "getaddoutfitnames" => (
                wearable_layers()
                    .into_iter()
                    .filter(|layer| self.locks.can_wear_layer(layer))
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            "getremoutfitnames" => (
                wearable_layers()
                    .into_iter()
                    .filter(|layer| host.worn_layer(layer) && self.locks.can_remove_layer(layer))
                    .collect::<Vec<_>>()
                    .join(","),
                CmdRet::Success,
            ),
            _ => (String::new(), CmdRet::Success),
        }
    }

    fn reply_getattach<H: Host>(&self, host: &H, cmd: &Command) -> (String, CmdRet) {
        let points = host.attachment_points();
        if cmd.option.is_empty() {
            let mut bits = String::from("0");
            for point in points {
                bits.push(if host.worn_on_point(&point).is_empty() { '0' } else { '1' });
            }
            (bits, CmdRet::Success)
        } else if points.iter().any(|p| p == &cmd.option) {
            (
                if host.worn_on_point(&cmd.option).is_empty() {
                    "0".into()
                } else {
                    "1".into()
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
                    .map(|layer| if host.worn_layer(layer) { '1' } else { '0' })
                    .collect(),
                CmdRet::Success,
            )
        } else if wearable_layers().contains(&cmd.option.as_str()) {
            (
                if host.worn_layer(&cmd.option) { "1" } else { "0" }.into(),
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
            .filter(|child| !child.name.starts_with('.') && !child.name.contains('/'))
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
        for child in folder.children.iter().filter(|c| !c.name.starts_with('.')) {
            reply.push_str(&format!("|{},{}", wear_code(host, child), child.name));
        }
        (reply, CmdRet::Success)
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
        let nums: Vec<f32> = values.iter().map(|(_, v)| *v).collect();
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
        self.objects.values().find_map(|obj| {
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
                    self.locks.add_attach_object(object_id, object_id);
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
            "detach" if option.is_empty() => self.locks.remove_attach_object(object_id, object_id),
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
            } else if matches!(
                entry.canonical,
                "addattach" | "detach" | "remattach" | "addoutfit" | "remoutfit"
            ) {
                // point or wearable names are accepted as-is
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
        OptionKind::Folder if option.is_empty() && matches!(param_type, ParamType::Force | ParamType::Add | ParamType::Remove) => {
            Err(CmdRet::FailedOption)
        }
        _ => Ok(()),
    }
}

fn find_folder_clone(folder: &crate::host::Folder, path: &str) -> Option<crate::host::Folder> {
    let mut current = folder.clone();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        let part_l = part.to_ascii_lowercase();
        current = current.children.into_iter().find(|child| {
            let name = child.name.to_ascii_lowercase();
            name == part_l || (!child.name.starts_with('.') && name.contains(&part_l))
        })?;
    }
    Some(current)
}

fn wear_code<H: Host>(host: &H, folder: &crate::host::Folder) -> String {
    let direct = folder_wear_digit(host, &folder.items);
    let nested = {
        let mut items = Vec::new();
        fn collect(folder: &crate::host::Folder, items: &mut Vec<crate::host::WornItem>) {
            for child in &folder.children {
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
            item.layer
                .as_ref()
                .map(|layer| host.worn_layer(layer))
                .unwrap_or_else(|| {
                    item.point
                        .as_ref()
                        .map(|point| host.worn_on_point(point).iter().any(|w| w.id == item.id))
                        .unwrap_or(false)
                })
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

    pub fn can_send_im(&self, recipient: &str) -> bool {
        if self.has("sendimto") && self.is_exception("sendimto", recipient) {
            return false;
        }
        if self.has("sendim") && !self.is_exception("sendim", recipient) {
            return false;
        }
        true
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
                    && self.far_touch_allows_at(host, object_id, offset, true)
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
        if avatar_id == agent_id {
            return true;
        }
        if !self.has("shownames") {
            return true;
        }
        self.is_exception("shownames", avatar_id)
    }

    pub fn can_stand<H: Host>(&self, host: &H) -> bool {
        !self.has("unsit") || !host.is_sitting()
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
        if self.has("tplocal") && distance >= self.modifier_min("tplocal", 1.5).min(1.5) {
            return false;
        }
        true
    }

    pub fn can_accept_tp_offer(&self, sender: &str) -> bool {
        (!self.has("tplure") || self.is_exception("tplure", sender)) && !self.has("unsit")
    }

    pub fn can_accept_tp_request(&self, sender: &str) -> bool {
        !self.has("tprequest") || self.is_exception("tprequest", sender)
    }

    pub fn auto_accept_tp(&self, sender: &str) -> bool {
        self.has("accepttp") || self.is_exception("accepttp", sender)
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
        !self.has("redirchat")
    }

    pub fn can_change_camera_fov(&self, object_id: &str) -> bool {
        !self.has("setcam") || self.object_has(object_id, "setcam")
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

    pub fn camera_fov_limits(&self) -> Option<(f32, f32)> {
        if !self.has("setcam_fovmin") && !self.has("setcam_fovmax") {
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

    pub fn can_login_last_location(&self) -> bool {
        self.settings.login_last_location && !self.has("tploc") && !self.has("unsit")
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
        !self.has("edit") && !self.has("viewtransparent")
    }

    pub fn can_view_wireframe(&self) -> bool {
        !self.has("viewwireframe")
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
        if let Some(layer) = layer {
            if host.worn_layer(layer) && !self.locks.can_remove_layer(layer) {
                return false;
            }
        }
        true
    }

    pub fn can_unwear_item(&self, folder: &str, layer: Option<&str>, point: Option<&str>, shared: bool, nostrip: bool) -> bool {
        if nostrip {
            return false;
        }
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

    pub fn redir_chat_channel(&self) -> Option<i32> {
        self.objects.values().find_map(|obj| {
            obj.commands.iter().find_map(|cmd| {
                if cmd.canonical == "redirchat" {
                    cmd.option.parse().ok()
                } else {
                    None
                }
            })
        })
    }

    pub fn redir_emote_channel(&self) -> Option<i32> {
        self.objects.values().find_map(|obj| {
            obj.commands.iter().find_map(|cmd| {
                if cmd.canonical == "rediremote" {
                    cmd.option.parse().ok()
                } else {
                    None
                }
            })
        })
    }

    fn is_channel_exception(&self, behaviour: &str, channel: i32) -> bool {
        let text = channel.to_string();
        self.is_exception(behaviour, &text)
    }
}
