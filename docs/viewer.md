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

Object-context force wear such as `@attachthis:Outfit=force` can return `SuccessDelayed` when the issuing attachment or shared inventory is not ready yet. The engine keeps that command, and any later commands from the same OwnerSay. Call `process_retained` after `inventory_ready` is true.

Queued force-wear is flushed before `@addattach`, `@remattach`, `@detach`, `@addoutfit`, and `@remoutfit` change locks. A viewer that queues wear should apply it in `Host::flush_pending_wear`.

When an object is detached or deleted, call `engine.clear_issuer(object_id)`.
When an attachment finishes rezzing, call `engine.on_attach(&host, object_id)` so a pending `@detach=n` can lock it.

IM queries (`@version`, `@list`, `@except`, `@stopim`) go through `engine.process_im_query(...)`. `@list` and `@except` ask `Host::approve_im_query`. Return `Allow` or `Deny` to answer at once. Return `Pending` to wait for the user, then call `engine.answer_im_query(...)`.

## Host

Implement every required `Host` method. Defaults exist for world classification, distances, worn items, and IM consent. A real viewer should override:

- `object_kind`, `object_root`, `object_owner`, `object_attach_point`
- `distance_to_object`, `distance_to_object_at`, `distance_to_avatar`, `has_open_session`
- `worn_items`, `item_folder`, `item_is_shared`, `item_nostrip`
- `approve_im_query`, `inventory_ready`, `flush_pending_wear`
- sit, wear, detach, teleport, camera, environment, debug, overlay, sphere, replies

The engine never sits, wears, or teleports by itself except when a force command asks the host to do it.

## Queries the viewer must call

Before the matching viewer action, ask the engine:

| Viewer action | Engine query |
| --- | --- |
| Sit / stand / jump / fly | `can_sit_object`, `can_sit_object_at`, `can_ground_sit`, `can_stand`, `can_jump_now`, `can_fly_now` |
| Chat and IM | `can_send_chat`, `can_send_channel`, `can_recv_chat`, `can_recv_emote`, `can_send_im_now`, `can_recv_im`, `can_start_im` |
| Names and UI | `can_show_name`, `can_show_name_tag`, `can_show_location`, `can_show_inventory`, `can_show_minimap`, `can_show_world_map`, `can_show_nearby`, `can_show_hover_text`, `hide_locked_inventory` |
| Touch, edit, interact | `can_touch`, `can_touch_at`, `touch_this_ignores_click`, `can_edit`, `can_interact`, `can_interact_at` |
| Teleport | `can_teleport_location`, `can_teleport_landmark`, `can_teleport_local`, `can_accept_tp_offer`, `can_accept_tp_request`, `auto_accept_tp` |
| Inventory | `can_wear_item`, `can_replace_item`, `can_unwear_item`, `can_detach_object`, `can_give_inventory`, `can_give_inventory_any`, `can_accept_shared_offer` |
| Camera, group, env, debug | `can_change_camera_fov`, `can_change_to_mouselook`, `camera_distance_limits`, `camera_fov_limits`, `can_change_group`, `can_change_environment`, `can_change_debug` |
| Other | `can_buy`, `can_pay_avatar`, `can_pay_object`, `can_rez`, `can_build`, `can_play_gestures`, `can_view_note`, `can_view_script`, `can_view_texture`, `redir_chat_channel`, `redir_emote_channel`, `chat_volume` |

`@shownametags=n` still shows the wearer's own nametag.

Pass the click offset into `can_touch_at`, `can_interact_at`, and `can_sit_object_at` so `@fartouch` and `@sittp` measure the clicked point. Folder locks and folder force commands fail when the shared folder is missing.

`Settings.forbid_give_to_rlv` defaults to true, matching Firestorm. When it is true, `can_accept_shared_offer` is false. `Settings.wear_replace_unlocked` decides whether a replace may land on a locked attachment point. `Settings.touch_this_ignore_clicks` makes `touch_this_ignores_click` true for a blocked `@touchthis` object.

Compatibility `@version` replies use `engine.is_compatibility_object(creator, name)` after the viewer fills `Settings.compatibility`. Folder names that start with the wear prefixes are classified by `engine.folder_wear_replace(folder_name)`.

## What the viewer still owns

RLVx does not draw UI, send network packets, or change the scene except through `Host`. If a later command needs a new viewer action, the host trait grows and the viewer implements that action.
