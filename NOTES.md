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

## Tests

cargo test is green. 16 tests.

## Still left

The viewer still has to do viewer work. Aurora can depend on the crate as is. Firestorm would need a C ABI if it is going to call this library. After a viewer is wired, we still need a live side by side check against Firestorm.
