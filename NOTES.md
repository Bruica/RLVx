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

Temp attachments are ignored when that setting is off. A refused experience attach is blocked by object name, then by UUID once the temp attach rezzes, and any rules it already set are cleared. IM @list uses the Firestorm dump and strings. Channel replies truncate at 1023 bytes. filter_chat follows the Firestorm sendchat rules. @sitground while seated waits for the stand. Forced detach skips nostrip. @getsitid returns the seat root. Named queries cover alwaysrun, temprun, showself, and showselfhead.

## Tests

cargo test is green. 26 tests.

## Still left

The viewer still has to do viewer work. Aurora can depend on the crate once it implements Host, including pending IM consent, click offset, queued wear flush, temp attach intake, experience allow and block, filter_chat, and on_stand for pending ground sit. Firestorm would need a C ABI if it is going to call this library. After a viewer is wired, we still need a live side by side check against Firestorm.
