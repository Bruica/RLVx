# Project notes

Copyright (c) 2026 RLVx contributors. LGPL 2.1 only. See LICENSE and NOTICE.

A viewer can hook RLVx up now. They implement Host, feed OwnerSay into the engine, and ask the can_* methods before doing anything. The library handles parsing, restriction state, exceptions, locks, settings, force decisions, and the yes or no answers. The viewer still has to sit, wear, teleport, send replies, draw UI, and talk to the sim.

## Hookup

The full writeup is in docs/viewer.md. Short version:

1. Create the engine with Engine::with_settings from the viewer's RLVa options.
2. Feed OwnerSay with process_owner_say. If the viewer is not ready, call process_retained later.
3. Implement Host for world actions and the object and inventory facts the engine asks for.
4. Before a user action, ask the matching query. can_sit_object, can_recv_chat, can_wear_item, can_touch, and the rest of the list in the viewer doc.
5. On detach, call clear_issuer. On attach rez, call on_attach.

## Library side

The rules a viewer would otherwise have to reinvent are in the engine now. That includes Firestorm strict and permissive exceptions, _sec versus ordinary restrictions, #RLV and unshared folder locks, attachment and wearable locks, IM distance and open session checks, touch, edit, sit, and teleport queries, IM @list and @except consent, and the RLVa settings that change command results.

Folder locks and folder force commands fail when the shared folder is missing. @list and @except can wait for consent instead of denying on the first call. Force wear flushes before attachment and wearable lock changes, and object-context wear can come back delayed until inventory is ready. Touch and sit queries can take a click offset. Wear replace, touchthis click ignore, give-to-#RLV, and hide locked inventory now change the answers a viewer asks for.

Temp attachments are ignored when that setting is off. Default settings already block the Firestorm experience UUID bfe25fb4-222c-11e5-85a2-fa4c4ccaa202. A refused experience attach stores the object name. Commands from that object still run until the UUID is known. After the temp attach rezzes, the library blocks that UUID and clears any rules it already set. Unresolved names expire after 300 seconds. IM @list uses the Firestorm dump, object UUID order, and strings. Deny, @stopim, and IM @version go out as busy IMs. Allowed @list and @except go out as normal IMs. @stopim also ends an open P2P session. Channel replies truncate at 1023 bytes. filter_chat follows the Firestorm sendchat rules. @sitground while seated waits for the stand. Forced detach uses the attachment object id and skips nostrip. is_sitting is required on Host. @getsitid returns the seat root, the agent UUID on a ground sit, or the null UUID when standing. @getpath takes a wearable layer, attachment point, attachment UUID, or an empty option for the issuing attachment. Named queries cover alwaysrun, temprun, showself, and showselfhead.

OwnerSay now follows Firestorm intake: no trim, length greater than 3, and a delayed command does not stop the rest of the comma list. @clear filters on the param. @getcommand defaults to semicolon. Missing issuers are cleared from on_gc. Force detach and remoutfit accept the empty, group, and UUID forms. Restriction addattach, remattach, and detach accept a real attach-point name only. @detach=n locks the attachment root. Forced remoutfit returns success and skips locked or nostrip clothing. Inventory replies, wear prefixes, setgroup throttle, camera preset locks, overlay tween, hover clamp, and notify wear or sit strings follow Firestorm. @getoutfitnames uses wearable enum order and fails on an option. @findfolder splits && criteria. Forced attach returns success and skips locked items. User unwear allows nostrip. Clothing replace still respects remove locks. @camzoommin and @camzoommax rewrite to FOV limits. @setcam uses only that object's camera modifiers.

## Tests

cargo test is green. 28 tests.

## Still left

The viewer still has to do viewer work. Aurora can depend on the crate once it implements Host, including pending IM consent, click offset, queued wear flush, temp attach intake, experience allow and block, busy IM and session close, filter_chat, and on_stand for pending ground sit. AttachmentResources lookup stays on the viewer. Firestorm would need a C ABI if it is going to call this library. After a viewer is wired, we still need a live side by side check against Firestorm.
