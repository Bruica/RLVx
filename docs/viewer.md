# Viewer integration

Copyright (c) 2026 RLVx contributors. LGPL 2.1 only. See LICENSE and NOTICE.

A viewer uses RLVx by implementing `Host` and calling the engine. The library parses OwnerSay, stores restrictions, answers queries, and decides whether an action is allowed. The viewer performs the action.

## Startup

```rust
use rlvx::{Engine, Settings};

let mut settings = Settings::default();
settings.enabled = true;
settings.experimental = true;
let mut engine = Engine::with_settings(settings);
```

Keep `Settings` in the viewer and call `engine.set_settings(...)` when the user changes RLVa options.

## Command intake

When an object says a line that starts with `@`:

```rust
let results = engine.process_owner_say(&mut host, object_id, message);
```

If the viewer is not ready, commands return `Retained`. Call `engine.process_retained(&mut host)` after login or region crossing.

OwnerSay must start with `@` and be longer than 3 characters. The library lowercases the line and splits on commas without trimming. Object-context force wear such as `@attachthis:Outfit=force` can return `SuccessDelayed` when the issuing attachment or shared inventory is not ready yet. The engine keeps that command and still runs the rest of the same OwnerSay. Call `process_retained` after `inventory_ready` is true.

Queued force-wear is flushed before `@addattach`, `@remattach`, `@detach`, `@addoutfit`, and `@remoutfit` change locks. A viewer that queues wear should apply it in `Host::flush_pending_wear`.

When an object is detached or deleted, call `engine.clear_issuer(object_id)`.
When an attachment finishes rezzing, call `engine.on_attach(&mut host, object_id)` so a pending `@detach=n` can lock it. If that attachment is a refused experience temp attach, `on_attach` also fills the blocked UUID from the object name and clears any rules the object already set.

OwnerSay from a temp attachment is ignored when `Settings.enable_temp_attach` is off. Experience attach uses `engine.is_allowed_experience(experience_id, maturity)` and `engine.on_experience_attach(&host, experience_id, maturity, object_name)`. Maturity is the SL access byte: PG 13, Mature 21, Adult 42. The default threshold is Mature. `Settings::default()` already blocks `bfe25fb4-222c-11e5-85a2-fa4c4ccaa202`, matching Firestorm `RLVaBlockedExperiences`.

A refused experience attach stores the object name. Commands from that object still run until the UUID is known. While `engine.has_unresolved_blocked_object(&host)` is true, the viewer should fetch AttachmentResources and then call `on_attach` or `engine.resolve_blocked_attachment`. After the name matches, the library blocks that UUID and clears the object's rules. Unresolved names expire after 300 seconds. Call `engine.on_gc(&mut host)` on the viewer idle tick so those names drop and missing issuers are cleared.

IM queries (`@version`, `@list`, `@except`, `@stopim`) go through `engine.process_im_query(...)`. `@list` and `@except` ask `Host::approve_im_query`. Return `Allow` or `Deny` to answer at once. Return `Pending` to wait for the user, then call `engine.answer_im_query(...)`. Allowed `@list` and `@except` go out through `Host::send_im`. Deny, `@stopim`, and IM `@version` go out through `Host::send_busy_im`, matching Firestorm `sendBusyMessage`. `@list` dumps the Firestorm behaviours text in object UUID order, then the `@except` hint. If `@stopim` finds an open P2P session, the engine also calls `Host::end_im_session`.

Channel replies longer than 1023 bytes are truncated. Console channel 0 can keep the full text. IM dumps are split on newlines.

## Host

Implement every required `Host` method. Defaults exist for world classification, distances, worn items, and IM consent. A real viewer should override:

- `object_kind`, `object_root`, `object_owner`, `object_attach_point`, `object_name`, `lookup_name`, `object_exists`
- `is_temp_attachment`
- `distance_to_object`, `distance_to_object_at`, `distance_to_avatar`, `has_open_session`
- `worn_items`, `item_folder`, `item_is_shared`, `item_nostrip`
- `groups`, `set_group_role`, `attachment_group`, `attachment_is_hud`
- `approve_im_query`, `inventory_ready`, `flush_pending_wear`
- `send_im`, `send_busy_im`, `end_im_session`, `has_open_session`
- `overlay_exists`, `overlay_tween`
- sit, wear, detach, teleport, camera, environment, debug, overlay, sphere, replies

`WornItem.object_id` should be the attached object UUID when the worn item is an attachment. Forced detach uses that id and skips an attachment that has no `object_id`. `@detachme` still asks the host to detach the issuing object, including nostrip items.

`Host::sitting_on` is the seat object, or none when standing or sitting on the ground. `Host::is_sitting` is required and is true for both object sit and ground sit. `@getsitid` replies with `object_root` of the seat, the agent UUID on a ground sit, or the null UUID when standing.

`@getpath` and `@getpathnew` take an empty option for the issuing attachment, a wearable layer, an attachment point, or a worn attachment object UUID. `WornItem.object_id` has to match that UUID.

`@detach=n` locks `object_root` of the issuing attachment. Fill `Folder.id` with the inventory UUID so `@getinvworn` can sort child folders the way Firestorm does. `can_add_wearable` defaults to clothing max 5 and body-part max 1. Force wear calls `wear_item` for each allowed item. Set `WornItem.gesture` and `gesture_active` so `@getinvworn` can count gestures. `can_detach_object` needs the host so folder locks can be checked.

The engine never sits, wears, or teleports by itself except when a force command asks the host to do it.

## Queries the viewer must call

Before the matching viewer action, ask the engine:

| Viewer action | Engine query |
| --- | --- |
| Sit / stand / jump / fly / run | `can_sit_object`, `can_sit_object_at`, `can_ground_sit`, `can_stand`, `can_jump_now`, `can_fly_now`, `can_alwaysrun`, `can_temprun` |
| Chat and IM | `can_send_chat`, `filter_chat`, `should_redir_chat`, `can_send_channel`, `can_recv_chat`, `can_recv_emote`, `can_send_im`, `can_send_im_now`, `can_recv_im`, `can_start_im` |
| Names and UI | `can_show_name`, `can_show_name_in`, `can_show_name_tag`, `can_show_self`, `can_show_self_head`, `can_show_location`, `can_show_inventory`, `can_show_minimap`, `can_show_world_map`, `can_show_nearby`, `can_show_hover_text`, `can_highlight_transparent`, `can_view_transparent`, `can_view_wireframe`, `hide_locked_inventory` |
| Touch, edit, interact | `can_touch`, `can_touch_at`, `touch_this_ignores_click`, `can_edit`, `can_interact`, `can_interact_at` |
| Teleport | `can_teleport_location`, `can_teleport_landmark`, `can_teleport_local`, `can_accept_tp_offer`, `can_accept_tp_request`, `auto_accept_tp`, `auto_accept_tp_request`, `can_login_last_location` |
| Inventory | `can_wear_item`, `can_replace_item`, `can_unwear_item`, `can_detach_object`, `can_give_inventory`, `can_give_inventory_any`, `can_accept_shared_offer`, `can_move_folder`, `can_paste_inventory` |
| Camera, group, env, debug | `can_change_camera_fov`, `can_change_to_mouselook`, `camera_distance_limits`, `camera_origin_distance_limits`, `camera_fov_limits`, `can_change_group`, `can_change_environment`, `can_change_debug` |
| Other | `can_buy`, `can_pay_avatar`, `can_pay_object`, `can_rez`, `can_build`, `can_play_gestures`, `can_view_note`, `can_view_script`, `can_view_texture`, `redir_chat_channels`, `redir_emote_channels`, `chat_volume` |

`@shownametags=n` still shows the wearer's own nametag.

When `@sendchat=n` is held, pass outgoing channel 0 text through `filter_chat`. OOC `((...))` stays if `Settings.can_ooc` is true. Slash commands of 7 characters or less stay. Emotes with blocked punctuation are replaced. Other emotes are cut at 20 characters or the first dot unless `@emote` is held. Filtered text becomes `...` when `Settings.show_ellipsis` is true, otherwise empty. `@redirchat` uses `should_redir_chat`, which redirects only text that filter would hide. Send that text to every channel from `redir_chat_channels`. After wear, attach, reattach, sit, or stand, call `notify_wear`, `notify_attach`, `notify_reattach`, `notify_sit`, and the matching takeoff, detach, and stand helpers so `@notify` listeners get the Firestorm strings.

`@sitground=force` while seated on an object stands first. Call `engine.on_stand(&mut host)` after the stand finishes so the pending ground sit can run. Forced `@detach` and `@remattach` skip nostrip items.

Pass the click offset into `can_touch_at`, `can_interact_at`, and `can_sit_object_at` so `@fartouch` and `@sittp` measure the clicked point. Folder locks and folder force commands fail when the shared folder is missing.

`Settings.forbid_give_to_rlv` defaults to false, matching Firestorm `RestrainedLoveForbidGiveToRLV`. When it is true, `can_accept_shared_offer` is false. `Settings.wear_replace_unlocked` decides whether a replace may land on a locked attachment point. `Settings.touch_this_ignore_clicks` makes `touch_this_ignores_click` true for a blocked `@touchthis` object.

Compatibility `@version` replies use `engine.is_compatibility_object(creator, name)` after the viewer fills `Settings.compatibility`. Folder names that start with the wear prefixes are classified by `engine.folder_wear_replace(folder_name)`.

## What the viewer still owns

RLVx does not draw UI, send network packets, or change the scene except through `Host`. If a later command needs a new viewer action, the host trait grows and the viewer implements that action.
