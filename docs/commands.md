# RLVx command reference

Copyright (c) 2026 RLVx contributors. LGPL 2.1 only. See LICENSE and NOTICE.

Pre-extension RLVx implements the Firestorm RLVa catalog. Reported versions stay RLV 3.4.3 / RLVa 2.4.2, implementation id 13.

OwnerSay strings start with `@` and split on commas. Format is `behaviour[:option]=param`. `n`/`add` lock, `y`/`rem` unlock, `force` acts, and an integer is a reply channel.

Reply channels follow Firestorm: objects need a channel greater than 0, channel 0 is console-only, negatives fail, and `2147483647` fails.

## `acceptpermission`

- Name and aliases: acceptpermission
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `acceptpermission`
- RLVa behavior and host effect: Blocks auto-accept of permission requests. Host can_accept_permission() is false.
- Sample commands: @acceptpermission=n / @acceptpermission=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `accepttp`

- Name and aliases: accepttp
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `accepttp`
- RLVa behavior and host effect: Auto-accepts teleport offers. Exception UUID limits auto-accept to that avatar. Strict.
- Sample commands: @accepttp=n / @accepttp=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `accepttp_sec`

- Name and aliases: accepttp_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@accepttp_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `accepttp`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@accepttp_sec=n` then `@accepttp_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `accepttprequest`

- Name and aliases: accepttprequest
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `accepttprequest`
- RLVa behavior and host effect: Auto-accepts teleport requests. Exception UUID limits auto-accept to that avatar. Strict.
- Sample commands: @accepttprequest=n / @accepttprequest=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `accepttprequest_sec`

- Name and aliases: accepttprequest_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@accepttprequest_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `accepttprequest`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@accepttprequest_sec=n` then `@accepttprequest_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `addattach`

- Name and aliases: addattach
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: empty for every point, or a real attachment point name
- RLVa behavior and host effect: Blocks attaching. Point option blocks only that attachment point.
- Sample commands: @addattach=n / @addattach=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `addoutfit`

- Name and aliases: addoutfit
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfit`
- RLVa behavior and host effect: Blocks wearing clothes or body parts. Layer option blocks only that wearable.
- Sample commands: @addoutfit=n / @addoutfit=y / @addoutfit:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `allowidle`

- Name and aliases: allowidle
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `allowidle`
- RLVa behavior and host effect: Blocks going AFK or idle.
- Sample commands: @allowidle=n / @allowidle=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `alwaysrun`

- Name and aliases: alwaysrun
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `alwaysrun`
- RLVa behavior and host effect: Blocks always-run.
- Sample commands: @alwaysrun=n / @alwaysrun=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachthis`

- Name and aliases: attachthis
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachthis`
- RLVa behavior and host effect: Blocks attaching items from the named #RLV folder.
- Sample commands: @attachthis:Cuffs=n / @attachthis:Cuffs=y / @attachthis:Cuffs=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachallthis`

- Name and aliases: attachallthis
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachallthis`
- RLVa behavior and host effect: Blocks attaching items from the named #RLV folder and its subfolders.
- Sample commands: @attachallthis:Cuffs=n / @attachallthis:Cuffs=y / @attachallthis:Cuffs=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachthis_except`

- Name and aliases: attachthis_except
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachthis_except`
- RLVa behavior and host effect: Blocks attaching except from the named #RLV folder.
- Sample commands: @attachthis_except=n / @attachthis_except=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachallthis_except`

- Name and aliases: attachallthis_except
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachallthis_except`
- RLVa behavior and host effect: Blocks attaching except from the named folder and its subfolders.
- Sample commands: @attachallthis_except=n / @attachallthis_except=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `buy`

- Name and aliases: buy
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `buy`
- RLVa behavior and host effect: Blocks buying.
- Sample commands: @buy=n / @buy=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `chatwhisper`

- Name and aliases: chatwhisper
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `chatwhisper`
- RLVa behavior and host effect: Remaps whisper using Firestorm's chat-volume table.
- Sample commands: @chatwhisper=n / @chatwhisper=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `chatnormal`

- Name and aliases: chatnormal
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `chatnormal`
- RLVa behavior and host effect: Remaps normal chat using Firestorm's chat-volume table.
- Sample commands: @chatnormal=n / @chatnormal=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `chatshout`

- Name and aliases: chatshout
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `chatshout`
- RLVa behavior and host effect: Remaps shout using Firestorm's chat-volume table.
- Sample commands: @chatshout=n / @chatshout=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detach`

- Name and aliases: detach
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: restriction takes empty or a real attachment point name; force also takes a group, folder, or attachment UUID
- RLVa behavior and host effect: Blocks detaching. Empty restriction locks the attachment root. Point option blocks only that attachment point.
- Sample commands: @detach=n / @detach=y / @detach:chest=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachthis`

- Name and aliases: detachthis
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachthis`
- RLVa behavior and host effect: Blocks detaching items from the named #RLV folder.
- Sample commands: @detachthis:Cuffs=n / @detachthis:Cuffs=y / @detachthis:Cuffs=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachallthis`

- Name and aliases: detachallthis
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachallthis`
- RLVa behavior and host effect: Blocks detaching items from the named folder and its subfolders.
- Sample commands: @detachallthis:Cuffs=n / @detachallthis:Cuffs=y / @detachallthis:Cuffs=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachthis_except`

- Name and aliases: detachthis_except
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachthis_except`
- RLVa behavior and host effect: Blocks detaching except from the named #RLV folder.
- Sample commands: @detachthis_except=n / @detachthis_except=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachallthis_except`

- Name and aliases: detachallthis_except
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachallthis_except`
- RLVa behavior and host effect: Blocks detaching except from the named folder and its subfolders.
- Sample commands: @detachallthis_except=n / @detachallthis_except=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `edit`

- Name and aliases: edit
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `edit`
- RLVa behavior and host effect: Blocks editing except listed object UUIDs.
- Sample commands: @edit=n / @edit=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `editattach`

- Name and aliases: editattach
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `editattach`
- RLVa behavior and host effect: Blocks editing own attachments.
- Sample commands: @editattach=n / @editattach=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `editobj`

- Name and aliases: editobj
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `editobj`
- RLVa behavior and host effect: Blocks editing the named object. UUID option is required.
- Sample commands: @editobj=n / @editobj=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `editworld`

- Name and aliases: editworld
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `editworld`
- RLVa behavior and host effect: Blocks editing in-world objects.
- Sample commands: @editworld=n / @editworld=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `viewtransparent`

- Name and aliases: viewtransparent
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `viewtransparent`
- RLVa behavior and host effect: Blocks highlight transparent.
- Sample commands: @viewtransparent=n / @viewtransparent=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `viewwireframe`

- Name and aliases: viewwireframe
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `viewwireframe`
- RLVa behavior and host effect: Blocks wireframe.
- Sample commands: @viewwireframe=n / @viewwireframe=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `emote`

- Name and aliases: emote
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `emote`
- RLVa behavior and host effect: While @sendchat is held, lifts the 20 character emote cut. Emotes with blocked punctuation are still filtered.
- Sample commands: @emote=n / @emote=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `fartouch`

- Name and aliases: fartouch
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `fartouch`
- RLVa behavior and host effect: Blocks touching beyond the distance modifier. Default 1.5 m. Smallest modifier wins.
- Sample commands: @fartouch=n / @fartouch=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `fly`

- Name and aliases: fly
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `fly`
- RLVa behavior and host effect: Restriction blocks starting flight. Force starts or stops flight.
- Sample commands: @fly=n / @fly=y / @fly=force / @fly:false=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `interact`

- Name and aliases: interact
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `interact`
- RLVa behavior and host effect: Blocks pie-menu and interaction UI.
- Sample commands: @interact=n / @interact=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `jump`

- Name and aliases: jump
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `jump`
- RLVa behavior and host effect: Blocks jump. Host can_jump() is false.
- Sample commands: @jump=n / @jump=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `notify`

- Name and aliases: notify
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `notify`
- RLVa behavior and host effect: Registers a global listener. After @detach=n the listener receives /detach=n. Channel 0 fails.
- Sample commands: @notify=n / @notify=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `pay`

- Name and aliases: pay
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `pay`
- RLVa behavior and host effect: Blocks paying.
- Sample commands: @pay=n / @pay=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `permissive`

- Name and aliases: permissive
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `permissive`
- RLVa behavior and host effect: Makes strict restrictions from other objects permeable for this object's exceptions.
- Sample commands: @permissive=n / @permissive=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `recvchat`

- Name and aliases: recvchat
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvchat`
- RLVa behavior and host effect: Hides incoming chat except listed avatars. Strict.
- Sample commands: @recvchat=n / @recvchat=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvchat_sec`

- Name and aliases: recvchat_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvchat_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvchat`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvchat_sec=n` then `@recvchat_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `recvchatfrom`

- Name and aliases: recvchatfrom
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvchatfrom`
- RLVa behavior and host effect: Hides chat from the named avatar. UUID required. Strict.
- Sample commands: @recvchatfrom=n / @recvchatfrom=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvchatfrom_sec`

- Name and aliases: recvchatfrom_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvchatfrom_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvchatfrom`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvchatfrom_sec=n` then `@recvchatfrom_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `recvemote`

- Name and aliases: recvemote
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvemote`
- RLVa behavior and host effect: Hides incoming emotes except listed avatars. Strict.
- Sample commands: @recvemote=n / @recvemote=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvemote_sec`

- Name and aliases: recvemote_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvemote_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvemote`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvemote_sec=n` then `@recvemote_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `recvemotefrom`

- Name and aliases: recvemotefrom
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvemotefrom`
- RLVa behavior and host effect: Hides emotes from the named avatar. UUID required. Strict.
- Sample commands: @recvemotefrom=n / @recvemotefrom=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvemotefrom_sec`

- Name and aliases: recvemotefrom_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvemotefrom_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvemotefrom`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvemotefrom_sec=n` then `@recvemotefrom_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `recvim`

- Name and aliases: recvim
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvim`
- RLVa behavior and host effect: Blocks incoming IMs except listed avatars. Distance modifiers apply. Strict.
- Sample commands: @recvim=n / @recvim=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvim_sec`

- Name and aliases: recvim_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvim_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvim`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvim_sec=n` then `@recvim_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `recvimfrom`

- Name and aliases: recvimfrom
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `recvimfrom`
- RLVa behavior and host effect: Blocks IMs from the named avatar. UUID required. Strict.
- Sample commands: @recvimfrom=n / @recvimfrom=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `recvimfrom_sec`

- Name and aliases: recvimfrom_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@recvimfrom_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `recvimfrom`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@recvimfrom_sec=n` then `@recvimfrom_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `redirchat`

- Name and aliases: redirchat
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `redirchat`
- RLVa behavior and host effect: Redirects outgoing chat to the given channel. Option required.
- Sample commands: @redirchat=n / @redirchat=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `rediremote`

- Name and aliases: rediremote
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `rediremote`
- RLVa behavior and host effect: Redirects outgoing emotes to the given channel. Option required.
- Sample commands: @rediremote=n / @rediremote=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `remattach`

- Name and aliases: remattach
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: restriction takes empty or a real attachment point name; force also takes a group, folder, or attachment UUID
- RLVa behavior and host effect: Blocks removing attachments. Point option blocks only that point.
- Sample commands: @remattach=n / @remattach=y / @remattach:chest=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `remoutfit`

- Name and aliases: remoutfit
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `remoutfit`
- RLVa behavior and host effect: Blocks removing clothes. Layer option blocks only that wearable.
- Sample commands: @remoutfit=n / @remoutfit=y / @remoutfit:shirt=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `rez`

- Name and aliases: rez
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `rez`
- RLVa behavior and host effect: Blocks rezzing.
- Sample commands: @rez=n / @rez=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `sendchannel`

- Name and aliases: sendchannel
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendchannel`
- RLVa behavior and host effect: Blocks chat on non-zero channels. Channel option excepts that channel. Channel 0 fails. Strict.
- Sample commands: @sendchannel=n / @sendchannel=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `sendchannel_sec`

- Name and aliases: sendchannel_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@sendchannel_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `sendchannel`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@sendchannel_sec=n` then `@sendchannel_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `sendchannel_except`

- Name and aliases: sendchannel_except
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendchannel_except`
- RLVa behavior and host effect: Allows only listed non-zero channels. Strict and experimental.
- Sample commands: @sendchannel_except=n / @sendchannel_except=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict,experimental

## `sendchannel_except_sec`

- Name and aliases: sendchannel_except_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@sendchannel_except_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `sendchannel_except`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@sendchannel_except_sec=n` then `@sendchannel_except_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `sendchat`

- Name and aliases: sendchat
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendchat`
- RLVa behavior and host effect: Filters outgoing channel 0 chat through filter_chat. OOC, short slash commands, and allowed emotes can still pass.
- Sample commands: @sendchat=n / @sendchat=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `sendim`

- Name and aliases: sendim
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendim`
- RLVa behavior and host effect: Blocks outgoing IMs except listed avatars. Distance modifiers apply. Strict.
- Sample commands: @sendim=n / @sendim=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `sendim_sec`

- Name and aliases: sendim_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@sendim_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `sendim`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@sendim_sec=n` then `@sendim_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `sendimto`

- Name and aliases: sendimto
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendimto`
- RLVa behavior and host effect: Blocks IMs to the named avatar. UUID required. Strict.
- Sample commands: @sendimto=n / @sendimto=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `sendimto_sec`

- Name and aliases: sendimto_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@sendimto_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `sendimto`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@sendimto_sec=n` then `@sendimto_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `sendgesture`

- Name and aliases: sendgesture
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sendgesture`
- RLVa behavior and host effect: Blocks playing gestures.
- Sample commands: @sendgesture=n / @sendgesture=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setdebug`

- Name and aliases: setdebug
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setdebug`
- RLVa behavior and host effect: One object only. Blocks changing allowed debug settings.
- Sample commands: @setdebug=n / @setdebug=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setenv`

- Name and aliases: setenv
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setenv`
- RLVa behavior and host effect: One object only. Blocks changing environment.
- Sample commands: @setenv=n / @setenv=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setgroup`

- Name and aliases: setgroup
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setgroup`
- RLVa behavior and host effect: Restriction blocks changing active group. Force sets the named group, throttled to once per 60 seconds.
- Sample commands: @setgroup=n / @setgroup=y / @setgroup:none=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `share`

- Name and aliases: share
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `share`
- RLVa behavior and host effect: Blocks giving inventory except to listed avatars. Strict.
- Sample commands: @share=n / @share=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `share_sec`

- Name and aliases: share_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@share_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `share`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@share_sec=n` then `@share_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `sharedunwear`

- Name and aliases: sharedunwear
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sharedunwear`
- RLVa behavior and host effect: Blocks unwearing #RLV shared items.
- Sample commands: @sharedunwear=n / @sharedunwear=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `sharedwear`

- Name and aliases: sharedwear
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sharedwear`
- RLVa behavior and host effect: Blocks wearing #RLV shared items.
- Sample commands: @sharedwear=n / @sharedwear=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showhovertext`

- Name and aliases: showhovertext
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showhovertext`
- RLVa behavior and host effect: Hides hovertext except listed objects.
- Sample commands: @showhovertext=n / @showhovertext=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showhovertextall`

- Name and aliases: showhovertextall
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showhovertextall`
- RLVa behavior and host effect: Hides all hovertext.
- Sample commands: @showhovertextall=n / @showhovertextall=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showhovertexthud`

- Name and aliases: showhovertexthud
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showhovertexthud`
- RLVa behavior and host effect: Hides HUD hovertext.
- Sample commands: @showhovertexthud=n / @showhovertexthud=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showhovertextworld`

- Name and aliases: showhovertextworld
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showhovertextworld`
- RLVa behavior and host effect: Hides in-world hovertext.
- Sample commands: @showhovertextworld=n / @showhovertextworld=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showinv`

- Name and aliases: showinv
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showinv`
- RLVa behavior and host effect: Blocks the inventory window.
- Sample commands: @showinv=n / @showinv=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showloc`

- Name and aliases: showloc
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showloc`
- RLVa behavior and host effect: Hides location.
- Sample commands: @showloc=n / @showloc=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `showminimap`

- Name and aliases: showminimap
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showminimap`
- RLVa behavior and host effect: Hides the minimap.
- Sample commands: @showminimap=n / @showminimap=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `shownames`

- Name and aliases: shownames
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `shownames`
- RLVa behavior and host effect: Replaces names except listed avatars. Own name stays visible. Strict.
- Sample commands: @shownames=n / @shownames=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `shownames_sec`

- Name and aliases: shownames_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@shownames_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `shownames`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@shownames_sec=n` then `@shownames_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `shownametags`

- Name and aliases: shownametags
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `shownametags`
- RLVa behavior and host effect: Hides other avatars' nametags. Distance option keeps nearby tags. Own nametag stays visible. Strict.
- Sample commands: @shownametags=n / @shownametags=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `shownametags_sec`

- Name and aliases: shownametags_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@shownametags_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `shownametags`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@shownametags_sec=n` then `@shownametags_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `shownearby`

- Name and aliases: shownearby
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `shownearby`
- RLVa behavior and host effect: Hides nearby people lists.
- Sample commands: @shownearby=n / @shownearby=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `showself`

- Name and aliases: showself
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showself`
- RLVa behavior and host effect: Hides own avatar.
- Sample commands: @showself=n / @showself=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `showselfhead`

- Name and aliases: showselfhead
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showselfhead`
- RLVa behavior and host effect: Hides own head.
- Sample commands: @showselfhead=n / @showselfhead=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `showworldmap`

- Name and aliases: showworldmap
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `showworldmap`
- RLVa behavior and host effect: Hides the world map.
- Sample commands: @showworldmap=n / @showworldmap=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `sit`

- Name and aliases: sit
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: restriction takes no option; force requires a seat UUID
- RLVa behavior and host effect: Restriction blocks sitting. Force sits on the given object UUID. Issuing object's own sit lock is ignored.
- Sample commands: @sit=n / @sit=y / @sit:dddddddd-dddd-dddd-dddd-dddddddddddd=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `sittp`

- Name and aliases: sittp
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sittp`
- RLVa behavior and host effect: Blocks sit-teleport beyond the distance modifier. Default 1.5 m.
- Sample commands: @sittp=n / @sittp=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `standtp`

- Name and aliases: standtp
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `standtp`
- RLVa behavior and host effect: Blocks standing up via teleport.
- Sample commands: @standtp=n / @standtp=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `startim`

- Name and aliases: startim
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `startim`
- RLVa behavior and host effect: Blocks starting IMs except listed avatars. Strict.
- Sample commands: @startim=n / @startim=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `startim_sec`

- Name and aliases: startim_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@startim_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `startim`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@startim_sec=n` then `@startim_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `startimto`

- Name and aliases: startimto
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `startimto`
- RLVa behavior and host effect: Blocks starting an IM with the named avatar. UUID required. Strict.
- Sample commands: @startimto=n / @startimto=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `startimto_sec`

- Name and aliases: startimto_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@startimto_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `startimto`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@startimto_sec=n` then `@startimto_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `temprun`

- Name and aliases: temprun
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `temprun`
- RLVa behavior and host effect: Blocks temporary run.
- Sample commands: @temprun=n / @temprun=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchall`

- Name and aliases: touchall
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchall`
- RLVa behavior and host effect: Blocks all touch.
- Sample commands: @touchall=n / @touchall=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchattach`

- Name and aliases: touchattach
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchattach`
- RLVa behavior and host effect: Blocks touching attachments except listed objects.
- Sample commands: @touchattach=n / @touchattach=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchattachother`

- Name and aliases: touchattachother
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchattachother`
- RLVa behavior and host effect: Blocks touching others' attachments except listed objects.
- Sample commands: @touchattachother=n / @touchattachother=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchattachself`

- Name and aliases: touchattachself
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchattachself`
- RLVa behavior and host effect: Blocks touching own attachments.
- Sample commands: @touchattachself=n / @touchattachself=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchfar`

- Name and aliases: touchfar (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchfar`
- RLVa behavior and host effect: Synonym of fartouch. @getcommand still lists touchfar.
- Sample commands: @touchfar=n / @touchfar=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `touchhud`

- Name and aliases: touchhud
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchhud`
- RLVa behavior and host effect: Blocks HUD touch except listed objects.
- Sample commands: @touchhud=n / @touchhud=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchme`

- Name and aliases: touchme
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchme`
- RLVa behavior and host effect: Blocks others touching the wearer.
- Sample commands: @touchme=n / @touchme=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchthis`

- Name and aliases: touchthis
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchthis`
- RLVa behavior and host effect: Blocks touching the named object. UUID required.
- Sample commands: @touchthis=n / @touchthis=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `touchworld`

- Name and aliases: touchworld
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `touchworld`
- RLVa behavior and host effect: Blocks in-world touch except listed objects.
- Sample commands: @touchworld=n / @touchworld=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `tplm`

- Name and aliases: tplm
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tplm`
- RLVa behavior and host effect: Blocks landmark teleport.
- Sample commands: @tplm=n / @tplm=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `tploc`

- Name and aliases: tploc
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tploc`
- RLVa behavior and host effect: Blocks non-local teleport.
- Sample commands: @tploc=n / @tploc=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `tplocal`

- Name and aliases: tplocal
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tplocal`
- RLVa behavior and host effect: Blocks local teleport farther than the limit. Default 1.5 m, cap 256 m.
- Sample commands: @tplocal=n / @tplocal=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `tplure`

- Name and aliases: tplure
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tplure`
- RLVa behavior and host effect: Blocks accepting teleport lures except listed avatars. Strict.
- Sample commands: @tplure=n / @tplure=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `tplure_sec`

- Name and aliases: tplure_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@tplure_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `tplure`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@tplure_sec=n` then `@tplure_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `tprequest`

- Name and aliases: tprequest
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tprequest`
- RLVa behavior and host effect: Blocks sending teleport requests except listed avatars. Strict.
- Sample commands: @tprequest=n / @tprequest=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: strict

## `tprequest_sec`

- Name and aliases: tprequest_sec
- Origin: RLVa-only strict form
- Types: addrem
- Syntax: `@tprequest_sec[:option]=n|y`
- Options and defaults: same as the non-strict command
- RLVa behavior and host effect: strict form of `tprequest`. Exceptions apply only when `@permissive=n` is held.
- Sample commands: `@tprequest_sec=n` then `@tprequest_sec=y`
- Expected success result: strict restriction added or removed
- Expected failure cases: unknown if the base name is not strict; option; duplicate; unset
- Listed by `@getcommand`: yes, immediately after the strict base name
- Flags: strict

## `unsharedunwear`

- Name and aliases: unsharedunwear
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `unsharedunwear`
- RLVa behavior and host effect: Blocks unwearing items outside #RLV.
- Sample commands: @unsharedunwear=n / @unsharedunwear=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `unsharedwear`

- Name and aliases: unsharedwear
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `unsharedwear`
- RLVa behavior and host effect: Blocks wearing items outside #RLV.
- Sample commands: @unsharedwear=n / @unsharedwear=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `unsit`

- Name and aliases: unsit
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `unsit`
- RLVa behavior and host effect: Restriction blocks standing up. Force stands up. Issuing object's own unsit lock is ignored.
- Sample commands: @unsit=n / @unsit=y / @unsit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `viewnote`

- Name and aliases: viewnote
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `viewnote`
- RLVa behavior and host effect: Blocks opening notes.
- Sample commands: @viewnote=n / @viewnote=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `viewscript`

- Name and aliases: viewscript
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `viewscript`
- RLVa behavior and host effect: Blocks opening scripts.
- Sample commands: @viewscript=n / @viewscript=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `viewtexture`

- Name and aliases: viewtexture
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `viewtexture`
- RLVa behavior and host effect: Blocks opening textures.
- Sample commands: @viewtexture=n / @viewtexture=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam`

- Name and aliases: setcam
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam`
- RLVa behavior and host effect: One object only. Blocks camera controls.
- Sample commands: @setcam=n / @setcam=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_avdist`

- Name and aliases: setcam_avdist
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_avdist`
- RLVa behavior and host effect: Forces silhouette distance. Largest value wins. Numeric option required.
- Sample commands: @setcam_avdist=n / @setcam_avdist=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_avdistmin`

- Name and aliases: setcam_avdistmin
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_avdistmin`
- RLVa behavior and host effect: Sets minimum camera distance from the avatar.
- Sample commands: @setcam_avdistmin=n / @setcam_avdistmin=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_avdistmax`

- Name and aliases: setcam_avdistmax
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_avdistmax`
- RLVa behavior and host effect: Sets maximum camera distance from the avatar.
- Sample commands: @setcam_avdistmax=n / @setcam_avdistmax=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_origindistmin`

- Name and aliases: setcam_origindistmin
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_origindistmin`
- RLVa behavior and host effect: Sets minimum camera distance from the focus origin.
- Sample commands: @setcam_origindistmin=n / @setcam_origindistmin=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_origindistmax`

- Name and aliases: setcam_origindistmax
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_origindistmax`
- RLVa behavior and host effect: Sets maximum camera distance from the focus origin.
- Sample commands: @setcam_origindistmax=n / @setcam_origindistmax=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_eyeoffset`

- Name and aliases: setcam_eyeoffset
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_eyeoffset`
- RLVa behavior and host effect: Restriction or force that sets camera eye offset.
- Sample commands: @setcam_eyeoffset:<0,0,0.2>=n / @setcam_eyeoffset:<0,0,0.2>=y / @setcam_eyeoffset:<0,0,0.2>=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_eyeoffsetscale`

- Name and aliases: setcam_eyeoffsetscale
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_eyeoffsetscale`
- RLVa behavior and host effect: Restriction or force that sets camera eye-offset scale.
- Sample commands: @setcam_eyeoffsetscale:1.2=n / @setcam_eyeoffsetscale:1.2=y / @setcam_eyeoffsetscale:1=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_focusoffset`

- Name and aliases: setcam_focusoffset
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem, force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_focusoffset`
- RLVa behavior and host effect: Restriction or force that sets camera focus offset.
- Sample commands: @setcam_focusoffset:<0,0,0>=n / @setcam_focusoffset:<0,0,0>=y / @setcam_focusoffset:<0,0,0>=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_fovmin`

- Name and aliases: setcam_fovmin
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_fovmin`
- RLVa behavior and host effect: Sets minimum camera FOV.
- Sample commands: @setcam_fovmin=n / @setcam_fovmin=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_fovmax`

- Name and aliases: setcam_fovmax
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_fovmax`
- RLVa behavior and host effect: Sets maximum camera FOV.
- Sample commands: @setcam_fovmax=n / @setcam_fovmax=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_mouselook`

- Name and aliases: setcam_mouselook
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_mouselook`
- RLVa behavior and host effect: Blocks mouselook.
- Sample commands: @setcam_mouselook=n / @setcam_mouselook=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_textures`

- Name and aliases: setcam_textures
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_textures`
- RLVa behavior and host effect: Forces a texture on viewed objects. Optional UUID selects the texture.
- Sample commands: @setcam_textures=n / @setcam_textures=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_unlock`

- Name and aliases: setcam_unlock
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_unlock`
- RLVa behavior and host effect: Blocks unlocking camera focus.
- Sample commands: @setcam_unlock=n / @setcam_unlock=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `camavdist`

- Name and aliases: camavdist (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camavdist`
- RLVa behavior and host effect: Deprecated synonym of setcam_avdist. Still listed by @getcommand.
- Sample commands: @camavdist=n / @camavdist=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym,deprecated

## `camdistmin`

- Name and aliases: camdistmin (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camdistmin`
- RLVa behavior and host effect: Deprecated synonym of setcam_avdistmin.
- Sample commands: @camdistmin=n / @camdistmin=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym,deprecated

## `camdistmax`

- Name and aliases: camdistmax (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camdistmax`
- RLVa behavior and host effect: Deprecated synonym of setcam_avdistmax.
- Sample commands: @camdistmax=n / @camdistmax=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym,deprecated

## `camtextures`

- Name and aliases: camtextures (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camtextures`
- RLVa behavior and host effect: Deprecated synonym of setcam_textures.
- Sample commands: @camtextures=n / @camtextures=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym,deprecated

## `camzoommin`

- Name and aliases: camzoommin
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camzoommin`
- RLVa behavior and host effect: Deprecated camera zoom minimum.
- Sample commands: @camzoommin=n / @camzoommin=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: deprecated

## `camzoommax`

- Name and aliases: camzoommax
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camzoommax`
- RLVa behavior and host effect: Deprecated camera zoom maximum.
- Sample commands: @camzoommax=n / @camzoommax=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: deprecated

## `camunlock`

- Name and aliases: camunlock (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `camunlock`
- RLVa behavior and host effect: Deprecated synonym of setcam_unlock.
- Sample commands: @camunlock=n / @camunlock=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym,deprecated

## `setoverlay`

- Name and aliases: setoverlay
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setoverlay`
- RLVa behavior and host effect: Creates that object's overlay. Option on add fails. Overlay starts invisible until a texture is set.
- Sample commands: @setoverlay=n / @setoverlay=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setoverlay_touch`

- Name and aliases: setoverlay_touch
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setoverlay_touch`
- RLVa behavior and host effect: Overlay eats clicks.
- Sample commands: @setoverlay_touch=n / @setoverlay_touch=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setoverlay_tween`

- Name and aliases: setoverlay_tween
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setoverlay_tween`
- RLVa behavior and host effect: Tweens overlay alpha, tint, and duration. Option must have exactly three semicolon fields.
- Sample commands: @setoverlay_tween:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setsphere`

- Name and aliases: setsphere
- Origin: Shared RLV/RLVa or RLVa
- Types: addrem
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setsphere`
- RLVa behavior and host effect: Creates that object's vision sphere. At most six spheres.
- Sample commands: @setsphere=n / @setsphere=y
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attach`

- Name and aliases: attach
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attach`
- RLVa behavior and host effect: Force-wears and replaces the named #RLV folder.
- Sample commands: @attach:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachall`

- Name and aliases: attachall
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachall`
- RLVa behavior and host effect: Force-wears the named folder and subfolders, replacing.
- Sample commands: @attachall:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachover`

- Name and aliases: attachover
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachover`
- RLVa behavior and host effect: Force-wears the named folder without replacing.
- Sample commands: @attachover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachallover`

- Name and aliases: attachallover
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachallover`
- RLVa behavior and host effect: Force-wears the named folder and subfolders without replacing.
- Sample commands: @attachallover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachthisover`

- Name and aliases: attachthisover
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachthisover`
- RLVa behavior and host effect: Force-wears from the issuing object's folder context without replacing.
- Sample commands: @attachthisover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `attachallthisover`

- Name and aliases: attachallthisover
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachallthisover`
- RLVa behavior and host effect: Force-wears the issuing object's folder subtree without replacing.
- Sample commands: @attachallthisover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachall`

- Name and aliases: detachall
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachall`
- RLVa behavior and host effect: Force-detaches the named folder and subfolders. nostrip items stay worn.
- Sample commands: @detachall:chest=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `addoutfitall`

- Name and aliases: addoutfitall (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitall`
- RLVa behavior and host effect: Synonym of attachall.
- Sample commands: @addoutfitall:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitover`

- Name and aliases: addoutfitover (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitover`
- RLVa behavior and host effect: Synonym of attachover.
- Sample commands: @addoutfitover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitallover`

- Name and aliases: addoutfitallover (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitallover`
- RLVa behavior and host effect: Synonym of attachallover.
- Sample commands: @addoutfitallover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitthis`

- Name and aliases: addoutfitthis (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitthis`
- RLVa behavior and host effect: Synonym of attachthis force-wear.
- Sample commands: @addoutfitthis:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitallthis`

- Name and aliases: addoutfitallthis (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitallthis`
- RLVa behavior and host effect: Synonym of attachallthis force-wear.
- Sample commands: @addoutfitallthis:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitthisover`

- Name and aliases: addoutfitthisover (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitthisover`
- RLVa behavior and host effect: Synonym of attachthisover.
- Sample commands: @addoutfitthisover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `addoutfitallthisover`

- Name and aliases: addoutfitallthisover (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `addoutfitallthisover`
- RLVa behavior and host effect: Synonym of attachallthisover.
- Sample commands: @addoutfitallthisover:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `attachoverorreplace`

- Name and aliases: attachoverorreplace (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachoverorreplace`
- RLVa behavior and host effect: Synonym of attach replace wear.
- Sample commands: @attachoverorreplace:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `attachalloverorreplace`

- Name and aliases: attachalloverorreplace (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachalloverorreplace`
- RLVa behavior and host effect: Synonym of attachall replace wear.
- Sample commands: @attachalloverorreplace:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `attachthisoverorreplace`

- Name and aliases: attachthisoverorreplace (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachthisoverorreplace`
- RLVa behavior and host effect: Synonym of attachthis replace wear.
- Sample commands: @attachthisoverorreplace:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `attachallthisoverorreplace`

- Name and aliases: attachallthisoverorreplace (synonym)
- Origin: Shared RLV/RLVa, Firestorm synonym or deprecated name
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `attachallthisoverorreplace`
- RLVa behavior and host effect: Synonym of attachallthis replace wear.
- Sample commands: @attachallthisoverorreplace:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: synonym

## `adjustheight`

- Name and aliases: adjustheight
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `adjustheight`
- RLVa behavior and host effect: Sets hover height. Centimetre form or reference;scale;offset form. Empty or non-numeric option fails.
- Sample commands: @adjustheight:-5=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `detachme`

- Name and aliases: detachme
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `detachme`
- RLVa behavior and host effect: Detaches the issuing attachment.
- Sample commands: @detachme=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `setcam_focus`

- Name and aliases: setcam_focus
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_focus`
- RLVa behavior and host effect: Forces camera focus onto the given object UUID.
- Sample commands: @setcam_focus:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_fov`

- Name and aliases: setcam_fov
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_fov`
- RLVa behavior and host effect: Forces camera FOV in radians. Empty option resets default FOV 1.047.
- Sample commands: @setcam_fov:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `setcam_mode`

- Name and aliases: setcam_mode
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `setcam_mode`
- RLVa behavior and host effect: Forces mouselook, thirdperson, or reset. Empty option resets.
- Sample commands: @setcam_mode:Outfit=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `sitground`

- Name and aliases: sitground
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `sitground`
- RLVa behavior and host effect: Sits on the ground. If the avatar is seated on an object, stands first and finishes the ground sit after the stand.
- Sample commands: @sitground=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `tpto`

- Name and aliases: tpto
- Origin: Shared RLV/RLVa or RLVa
- Types: force
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `tpto`
- RLVa behavior and host effect: Teleports to local, regional, or looked-at coordinates. @tpto=n is unknown.
- Sample commands: @tpto:128/128/25=force
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `findfolder`

- Name and aliases: findfolder
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: one or more substrings joined by &&
- RLVa behavior and host effect: Replies with the deepest matching #RLV path. Hidden and ~ folders never match themselves.
- Sample commands: @findfolder=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `findfolders`

- Name and aliases: findfolders
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: one or more substrings joined by &&
- RLVa behavior and host effect: Replies with all matching #RLV paths. Hidden and ~ folders never match themselves.
- Sample commands: @findfolders=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getaddattachnames`

- Name and aliases: getaddattachnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getaddattachnames`
- RLVa behavior and host effect: Replies with attachment point names that can still be attached.
- Sample commands: @getaddattachnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getaddoutfitnames`

- Name and aliases: getaddoutfitnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: none
- RLVa behavior and host effect: Replies with wearable layers that can still be worn, in wearable enum order.
- Sample commands: @getaddoutfitnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getattach`

- Name and aliases: getattach
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getattach`
- RLVa behavior and host effect: Replies with a leading 0 plus one 0/1 per point, or 0/1 for a named point.
- Sample commands: @getattach=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getattachnames`

- Name and aliases: getattachnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getattachnames`
- RLVa behavior and host effect: Replies with attachment point names.
- Sample commands: @getattachnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_avdist`

- Name and aliases: getcam_avdist
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_avdist`
- RLVa behavior and host effect: Replies with current camera distance, three decimals.
- Sample commands: @getcam_avdist=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_avdistmin`

- Name and aliases: getcam_avdistmin
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_avdistmin`
- RLVa behavior and host effect: Replies with the active minimum camera distance, or empty when unset.
- Sample commands: @getcam_avdistmin=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_avdistmax`

- Name and aliases: getcam_avdistmax
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_avdistmax`
- RLVa behavior and host effect: Replies with the active maximum camera distance, or empty when unset.
- Sample commands: @getcam_avdistmax=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_fov`

- Name and aliases: getcam_fov
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_fov`
- RLVa behavior and host effect: Replies with FOV in radians, three decimals. Default 1.047.
- Sample commands: @getcam_fov=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_fovmin`

- Name and aliases: getcam_fovmin
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_fovmin`
- RLVa behavior and host effect: Replies with the active minimum FOV, or empty when unset.
- Sample commands: @getcam_fovmin=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_fovmax`

- Name and aliases: getcam_fovmax
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_fovmax`
- RLVa behavior and host effect: Replies with the active maximum FOV, or empty when unset.
- Sample commands: @getcam_fovmax=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcam_textures`

- Name and aliases: getcam_textures
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcam_textures`
- RLVa behavior and host effect: Replies with the forced camera texture UUID, or empty when unset.
- Sample commands: @getcam_textures=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getcommand`

- Name and aliases: getcommand
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getcommand`
- RLVa behavior and host effect: Lists dictionary names in Firestorm order, including synonyms, deprecated names, and _sec names. A channel reply is truncated at 1023 bytes.
- Sample commands: @getcommand=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getgroup`

- Name and aliases: getgroup
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getgroup`
- RLVa behavior and host effect: Replies with the active group name, or none.
- Sample commands: @getgroup=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getheightoffset`

- Name and aliases: getheightoffset
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getheightoffset`
- RLVa behavior and host effect: Replies with hover centimetres, two decimals. Any option fails.
- Sample commands: @getheightoffset=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getinv`

- Name and aliases: getinv
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getinv`
- RLVa behavior and host effect: Lists child folder names under #RLV or the named folder. Skips names starting with a dot.
- Sample commands: @getinv=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getinvworn`

- Name and aliases: getinvworn
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: empty for #RLV, or a shared folder path
- RLVa behavior and host effect: Replies |XY and |XY,child entries for direct non-hidden children, sorted by folder UUID. Digits: 0 none, 1 unworn, 2 partial, 3 all worn.
- Sample commands: @getinvworn=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getoutfit`

- Name and aliases: getoutfit
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getoutfit`
- RLVa behavior and host effect: Replies 17 wear bits, or 0/1 for a named layer.
- Sample commands: @getoutfit=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getoutfitnames`

- Name and aliases: getoutfitnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: none
- RLVa behavior and host effect: Replies with worn wearable layer names in wearable enum order.
- Sample commands: @getoutfitnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getpath`

- Name and aliases: getpath
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: empty for the issuing attachment, a wearable layer, an attachment point, or a worn attachment object UUID
- RLVa behavior and host effect: Replies with the #RLV path of a worn shared item.
- Sample commands: @getpath=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getpathnew`

- Name and aliases: getpathnew
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: empty for the issuing attachment, a wearable layer, an attachment point, or a worn attachment object UUID
- RLVa behavior and host effect: Replies with the newer #RLV path form of a worn shared item.
- Sample commands: @getpathnew=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getremattachnames`

- Name and aliases: getremattachnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: optional attachment group
- RLVa behavior and host effect: Replies with attachment points that have at least one force-detachable attachment.
- Sample commands: @getremattachnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getremoutfitnames`

- Name and aliases: getremoutfitnames
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: none
- RLVa behavior and host effect: Replies with clothing layers that can still be force-removed, in wearable enum order.
- Sample commands: @getremoutfitnames=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: experimental

## `getsitid`

- Name and aliases: getsitid
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: none
- RLVa behavior and host effect: Replies with the seat root UUID, the agent UUID on a ground sit, or the null UUID when standing.
- Sample commands: @getsitid=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getstatus`

- Name and aliases: getstatus
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getstatus`
- RLVa behavior and host effect: Replies with that object's held commands, leading separator, empty when none.
- Sample commands: @getstatus=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `getstatusall`

- Name and aliases: getstatusall
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `getstatusall`
- RLVa behavior and host effect: Concatenates every object's status string.
- Sample commands: @getstatusall=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `version`

- Name and aliases: version
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `version`
- RLVa behavior and host effect: Replies RestrainedLife viewer v3.4.3 (RLVa 2.4.2). Options are ignored.
- Sample commands: @version=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `versionnew`

- Name and aliases: versionnew
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `versionnew`
- RLVa behavior and host effect: Replies RestrainedLove viewer v3.4.3 (RLVa 2.4.2). Options are ignored.
- Sample commands: @versionnew=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `versionnum`

- Name and aliases: versionnum
- Origin: Shared RLV/RLVa or RLVa
- Types: reply
- Syntax: `@behaviour[:option]=param`
- Options and defaults: see Firestorm RLVa for `versionnum`
- RLVa behavior and host effect: Replies 3040300. Option impl replies 2040213. Any other option replies empty.
- Sample commands: @versionnum=1234
- Expected success result: command accepted; restriction, force, or reply applied
- Expected failure cases: syntax, option, param, unknown, lock, duplicate, unset, blocked
- Listed by `@getcommand`: yes
- Flags: none

## `clear`

- Name and aliases: clear
- Origin: Shared RLV/RLVa
- Types: clear
- Syntax: `@clear / @clear=sit`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Unlocks every restriction held by the issuing object. @clear=sit unlocks only that object's commands whose stored string contains sit.
- Sample commands: @clear / @clear=sit
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setrot`

- Name and aliases: setrot
- Origin: Shared RLV/RLVa
- Types: force
- Syntax: `@setrot:1.57=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets avatar rotation. Option must parse as a float. Angle is offset by 90 degrees.
- Sample commands: @setrot:1.57=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setoverlay_alpha`

- Name and aliases: setoverlay_alpha
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setoverlay_alpha:0.8=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only overlay alpha. Requires the sender to hold setoverlay. Empty option clears the modifier.
- Sample commands: @setoverlay_alpha:0.8=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setoverlay_texture`

- Name and aliases: setoverlay_texture
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setoverlay_texture:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only overlay texture. Non-UUID option fails.
- Sample commands: @setoverlay_texture:aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setoverlay_tint`

- Name and aliases: setoverlay_tint
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setoverlay_tint:<1,0,0>=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only overlay tint.
- Sample commands: @setoverlay_tint:<1,0,0>=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_mode`

- Name and aliases: setsphere_mode
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_mode:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere mode. Fails unheld behaviour before setsphere=n.
- Sample commands: @setsphere_mode:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_origin`

- Name and aliases: setsphere_origin
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_origin:0=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere origin.
- Sample commands: @setsphere_origin:0=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_color`

- Name and aliases: setsphere_color
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_color:<0,0,0>=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere colour.
- Sample commands: @setsphere_color:<0,0,0>=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_distmin`

- Name and aliases: setsphere_distmin
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_distmin:2=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere minimum distance.
- Sample commands: @setsphere_distmin:2=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_distmax`

- Name and aliases: setsphere_distmax
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_distmax:8=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere maximum distance.
- Sample commands: @setsphere_distmax:8=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_distextend`

- Name and aliases: setsphere_distextend
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_distextend:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere distance extend.
- Sample commands: @setsphere_distextend:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_param`

- Name and aliases: setsphere_param
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_param:<0,0,0,0>=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere parameters.
- Sample commands: @setsphere_param:<0,0,0,0>=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_tween`

- Name and aliases: setsphere_tween
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_tween:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere tween duration.
- Sample commands: @setsphere_tween:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_valuemin`

- Name and aliases: setsphere_valuemin
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_valuemin:0=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere minimum value.
- Sample commands: @setsphere_valuemin:0=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setsphere_valuemax`

- Name and aliases: setsphere_valuemax
- Origin: RLVa-only
- Types: local modifier
- Syntax: `@setsphere_valuemax:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Force-only sphere maximum value.
- Sample commands: @setsphere_valuemax:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `im_version`

- Name and aliases: im_version
- Origin: Shared RLV/RLVa
- Types: IM query
- Syntax: `IM @version`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: IM @version replies with the RestrainedLove form when IM queries are enabled.
- Sample commands: IM @version
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `im_stopim`

- Name and aliases: im_stopim
- Origin: RLVa-only
- Types: IM query
- Syntax: `IM @stopim`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Ends a blocked IM session, or reports that no IM session is active.
- Sample commands: IM @stopim
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `im_list`

- Name and aliases: im_list
- Origin: RLVa-only
- Types: IM query
- Syntax: `IM @list`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: IM list of held behaviours when IM queries are enabled.
- Sample commands: IM @list
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `im_except`

- Name and aliases: im_except
- Origin: RLVa-only
- Types: IM query
- Syntax: `IM @except`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: IM list of held exceptions when IM queries are enabled.
- Sample commands: IM @except
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_avatarsex`

- Name and aliases: getdebug_avatarsex
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_avatarsex=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting avatarsex. Unknown settings fail.
- Sample commands: @getdebug_avatarsex=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_avatarsex`

- Name and aliases: setdebug_avatarsex
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_avatarsex:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Writes debug setting avatarsex. Blocked while another object holds setdebug.
- Sample commands: @setdebug_avatarsex:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_aspectratio`

- Name and aliases: getdebug_aspectratio
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_aspectratio=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting aspectratio. Unknown settings fail.
- Sample commands: @getdebug_aspectratio=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_aspectratio`

- Name and aliases: setdebug_aspectratio
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_aspectratio:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: aspectratio is read-only, so setdebug fails disabled. Blocked while another object holds setdebug.
- Sample commands: @setdebug_aspectratio:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_renderresolutiondivisor`

- Name and aliases: getdebug_renderresolutiondivisor
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_renderresolutiondivisor=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting renderresolutiondivisor. Unknown settings fail.
- Sample commands: @getdebug_renderresolutiondivisor=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_renderresolutiondivisor`

- Name and aliases: setdebug_renderresolutiondivisor
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_renderresolutiondivisor:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Writes debug setting renderresolutiondivisor. Blocked while another object holds setdebug.
- Sample commands: @setdebug_renderresolutiondivisor:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_rlvaforbidgivetorldv`

- Name and aliases: getdebug_rlvaforbidgivetorldv
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_rlvaforbidgivetorldv=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting rlvaforbidgivetorldv. Unknown settings fail.
- Sample commands: @getdebug_rlvaforbidgivetorldv=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_rlvaforbidgivetorldv`

- Name and aliases: setdebug_rlvaforbidgivetorldv
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_rlvaforbidgivetorldv:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: rlvaforbidgivetorldv is read-only, so setdebug fails disabled. Blocked while another object holds setdebug.
- Sample commands: @setdebug_rlvaforbidgivetorldv:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_rlvanosetenv`

- Name and aliases: getdebug_rlvanosetenv
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_rlvanosetenv=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting rlvanosetenv. Unknown settings fail.
- Sample commands: @getdebug_rlvanosetenv=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_rlvanosetenv`

- Name and aliases: setdebug_rlvanosetenv
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_rlvanosetenv:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: rlvanosetenv is read-only, so setdebug fails disabled. Blocked while another object holds setdebug.
- Sample commands: @setdebug_rlvanosetenv:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getdebug_windlightuseatmosshaders`

- Name and aliases: getdebug_windlightuseatmosshaders
- Origin: RLVa-only
- Types: reply
- Syntax: `@getdebug_windlightuseatmosshaders=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads debug setting windlightuseatmosshaders. Unknown settings fail.
- Sample commands: @getdebug_windlightuseatmosshaders=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setdebug_windlightuseatmosshaders`

- Name and aliases: setdebug_windlightuseatmosshaders
- Origin: RLVa-only
- Types: force
- Syntax: `@setdebug_windlightuseatmosshaders:1=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: windlightuseatmosshaders is read-only, so setdebug fails disabled. Blocked while another object holds setdebug.
- Sample commands: @setdebug_windlightuseatmosshaders:1=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_asset`

- Name and aliases: setenv_asset
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_asset:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value asset. Blocked while another object holds setenv.
- Sample commands: @setenv_asset:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_asset`

- Name and aliases: getenv_asset
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_asset=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value asset.
- Sample commands: @getenv_asset=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_preset`

- Name and aliases: setenv_preset
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_preset:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value preset. Blocked while another object holds setenv.
- Sample commands: @setenv_preset:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_preset`

- Name and aliases: getenv_preset
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_preset=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value preset.
- Sample commands: @getenv_preset=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_daycycle`

- Name and aliases: setenv_daycycle
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_daycycle:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value daycycle. Blocked while another object holds setenv.
- Sample commands: @setenv_daycycle:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_daycycle`

- Name and aliases: getenv_daycycle
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_daycycle=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value daycycle.
- Sample commands: @getenv_daycycle=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_daytime`

- Name and aliases: setenv_daytime
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_daytime:0.5=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value daytime. Blocked while another object holds setenv.
- Sample commands: @setenv_daytime:0.5=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_daytime`

- Name and aliases: getenv_daytime
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_daytime=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value daytime.
- Sample commands: @getenv_daytime=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_ambient`

- Name and aliases: setenv_ambient
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_ambient:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value ambient. Blocked while another object holds setenv.
- Sample commands: @setenv_ambient:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_ambient`

- Name and aliases: getenv_ambient
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_ambient=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value ambient.
- Sample commands: @getenv_ambient=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_bluedensity`

- Name and aliases: setenv_bluedensity
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_bluedensity:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value bluedensity. Blocked while another object holds setenv.
- Sample commands: @setenv_bluedensity:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_bluedensity`

- Name and aliases: getenv_bluedensity
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_bluedensity=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value bluedensity.
- Sample commands: @getenv_bluedensity=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_bluehorizon`

- Name and aliases: setenv_bluehorizon
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_bluehorizon:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value bluehorizon. Blocked while another object holds setenv.
- Sample commands: @setenv_bluehorizon:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_bluehorizon`

- Name and aliases: getenv_bluehorizon
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_bluehorizon=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value bluehorizon.
- Sample commands: @getenv_bluehorizon=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_densitymultiplier`

- Name and aliases: setenv_densitymultiplier
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_densitymultiplier:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value densitymultiplier. Blocked while another object holds setenv.
- Sample commands: @setenv_densitymultiplier:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_densitymultiplier`

- Name and aliases: getenv_densitymultiplier
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_densitymultiplier=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value densitymultiplier.
- Sample commands: @getenv_densitymultiplier=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_distancemultiplier`

- Name and aliases: setenv_distancemultiplier
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_distancemultiplier:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value distancemultiplier. Blocked while another object holds setenv.
- Sample commands: @setenv_distancemultiplier:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_distancemultiplier`

- Name and aliases: getenv_distancemultiplier
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_distancemultiplier=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value distancemultiplier.
- Sample commands: @getenv_distancemultiplier=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_dropletradius`

- Name and aliases: setenv_dropletradius
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_dropletradius:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value dropletradius. Blocked while another object holds setenv.
- Sample commands: @setenv_dropletradius:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_dropletradius`

- Name and aliases: getenv_dropletradius
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_dropletradius=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value dropletradius.
- Sample commands: @getenv_dropletradius=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_hazedensity`

- Name and aliases: setenv_hazedensity
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_hazedensity:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value hazedensity. Blocked while another object holds setenv.
- Sample commands: @setenv_hazedensity:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_hazedensity`

- Name and aliases: getenv_hazedensity
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_hazedensity=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value hazedensity.
- Sample commands: @getenv_hazedensity=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_hazehorizon`

- Name and aliases: setenv_hazehorizon
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_hazehorizon:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value hazehorizon. Blocked while another object holds setenv.
- Sample commands: @setenv_hazehorizon:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_hazehorizon`

- Name and aliases: getenv_hazehorizon
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_hazehorizon=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value hazehorizon.
- Sample commands: @getenv_hazehorizon=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_icelevel`

- Name and aliases: setenv_icelevel
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_icelevel:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value icelevel. Blocked while another object holds setenv.
- Sample commands: @setenv_icelevel:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_icelevel`

- Name and aliases: getenv_icelevel
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_icelevel=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value icelevel.
- Sample commands: @getenv_icelevel=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_maxaltitude`

- Name and aliases: setenv_maxaltitude
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_maxaltitude:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value maxaltitude. Blocked while another object holds setenv.
- Sample commands: @setenv_maxaltitude:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_maxaltitude`

- Name and aliases: getenv_maxaltitude
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_maxaltitude=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value maxaltitude.
- Sample commands: @getenv_maxaltitude=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moisturelevel`

- Name and aliases: setenv_moisturelevel
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moisturelevel:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moisturelevel. Blocked while another object holds setenv.
- Sample commands: @setenv_moisturelevel:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moisturelevel`

- Name and aliases: getenv_moisturelevel
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moisturelevel=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moisturelevel.
- Sample commands: @getenv_moisturelevel=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_scenegamma`

- Name and aliases: setenv_scenegamma
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_scenegamma:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value scenegamma. Blocked while another object holds setenv.
- Sample commands: @setenv_scenegamma:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_scenegamma`

- Name and aliases: getenv_scenegamma
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_scenegamma=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value scenegamma.
- Sample commands: @getenv_scenegamma=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudcolor`

- Name and aliases: setenv_cloudcolor
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudcolor:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudcolor. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudcolor:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudcolor`

- Name and aliases: getenv_cloudcolor
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudcolor=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudcolor.
- Sample commands: @getenv_cloudcolor=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudcoverage`

- Name and aliases: setenv_cloudcoverage
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudcoverage:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudcoverage. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudcoverage:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudcoverage`

- Name and aliases: getenv_cloudcoverage
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudcoverage=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudcoverage.
- Sample commands: @getenv_cloudcoverage=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_clouddensity`

- Name and aliases: setenv_clouddensity
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_clouddensity:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value clouddensity. Blocked while another object holds setenv.
- Sample commands: @setenv_clouddensity:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_clouddensity`

- Name and aliases: getenv_clouddensity
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_clouddensity=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value clouddensity.
- Sample commands: @getenv_clouddensity=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_clouddetail`

- Name and aliases: setenv_clouddetail
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_clouddetail:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value clouddetail. Blocked while another object holds setenv.
- Sample commands: @setenv_clouddetail:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_clouddetail`

- Name and aliases: getenv_clouddetail
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_clouddetail=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value clouddetail.
- Sample commands: @getenv_clouddetail=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudscale`

- Name and aliases: setenv_cloudscale
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudscale:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudscale. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudscale:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudscale`

- Name and aliases: getenv_cloudscale
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudscale=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudscale.
- Sample commands: @getenv_cloudscale=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudscroll`

- Name and aliases: setenv_cloudscroll
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudscroll:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudscroll. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudscroll:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudscroll`

- Name and aliases: getenv_cloudscroll
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudscroll=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudscroll.
- Sample commands: @getenv_cloudscroll=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudtexture`

- Name and aliases: setenv_cloudtexture
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudtexture:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudtexture. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudtexture:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudtexture`

- Name and aliases: getenv_cloudtexture
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudtexture=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudtexture.
- Sample commands: @getenv_cloudtexture=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloudvariance`

- Name and aliases: setenv_cloudvariance
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloudvariance:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloudvariance. Blocked while another object holds setenv.
- Sample commands: @setenv_cloudvariance:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloudvariance`

- Name and aliases: getenv_cloudvariance
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloudvariance=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloudvariance.
- Sample commands: @getenv_cloudvariance=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moonbrightness`

- Name and aliases: setenv_moonbrightness
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moonbrightness:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moonbrightness. Blocked while another object holds setenv.
- Sample commands: @setenv_moonbrightness:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moonbrightness`

- Name and aliases: getenv_moonbrightness
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moonbrightness=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moonbrightness.
- Sample commands: @getenv_moonbrightness=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moonscale`

- Name and aliases: setenv_moonscale
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moonscale:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moonscale. Blocked while another object holds setenv.
- Sample commands: @setenv_moonscale:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moonscale`

- Name and aliases: getenv_moonscale
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moonscale=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moonscale.
- Sample commands: @getenv_moonscale=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moontexture`

- Name and aliases: setenv_moontexture
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moontexture:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moontexture. Blocked while another object holds setenv.
- Sample commands: @setenv_moontexture:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moontexture`

- Name and aliases: getenv_moontexture
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moontexture=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moontexture.
- Sample commands: @getenv_moontexture=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunglowsize`

- Name and aliases: setenv_sunglowsize
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunglowsize:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunglowsize. Blocked while another object holds setenv.
- Sample commands: @setenv_sunglowsize:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunglowsize`

- Name and aliases: getenv_sunglowsize
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunglowsize=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunglowsize.
- Sample commands: @getenv_sunglowsize=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunglowfocus`

- Name and aliases: setenv_sunglowfocus
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunglowfocus:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunglowfocus. Blocked while another object holds setenv.
- Sample commands: @setenv_sunglowfocus:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunglowfocus`

- Name and aliases: getenv_sunglowfocus
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunglowfocus=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunglowfocus.
- Sample commands: @getenv_sunglowfocus=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunlightcolor`

- Name and aliases: setenv_sunlightcolor
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunlightcolor:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunlightcolor. Blocked while another object holds setenv.
- Sample commands: @setenv_sunlightcolor:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunlightcolor`

- Name and aliases: getenv_sunlightcolor
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunlightcolor=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunlightcolor.
- Sample commands: @getenv_sunlightcolor=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunscale`

- Name and aliases: setenv_sunscale
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunscale:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunscale. Blocked while another object holds setenv.
- Sample commands: @setenv_sunscale:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunscale`

- Name and aliases: getenv_sunscale
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunscale=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunscale.
- Sample commands: @getenv_sunscale=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_suntexture`

- Name and aliases: setenv_suntexture
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_suntexture:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value suntexture. Blocked while another object holds setenv.
- Sample commands: @setenv_suntexture:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_suntexture`

- Name and aliases: getenv_suntexture
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_suntexture=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value suntexture.
- Sample commands: @getenv_suntexture=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_starbrightness`

- Name and aliases: setenv_starbrightness
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_starbrightness:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value starbrightness. Blocked while another object holds setenv.
- Sample commands: @setenv_starbrightness:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_starbrightness`

- Name and aliases: getenv_starbrightness
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_starbrightness=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value starbrightness.
- Sample commands: @getenv_starbrightness=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunazimuth`

- Name and aliases: setenv_sunazimuth
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunazimuth:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunazimuth. Blocked while another object holds setenv.
- Sample commands: @setenv_sunazimuth:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunazimuth`

- Name and aliases: getenv_sunazimuth
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunazimuth=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunazimuth.
- Sample commands: @getenv_sunazimuth=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunelevation`

- Name and aliases: setenv_sunelevation
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunelevation:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunelevation. Blocked while another object holds setenv.
- Sample commands: @setenv_sunelevation:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunelevation`

- Name and aliases: getenv_sunelevation
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunelevation=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunelevation.
- Sample commands: @getenv_sunelevation=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moonazimuth`

- Name and aliases: setenv_moonazimuth
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moonazimuth:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moonazimuth. Blocked while another object holds setenv.
- Sample commands: @setenv_moonazimuth:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moonazimuth`

- Name and aliases: getenv_moonazimuth
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moonazimuth=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moonazimuth.
- Sample commands: @getenv_moonazimuth=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_moonelevation`

- Name and aliases: setenv_moonelevation
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_moonelevation:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value moonelevation. Blocked while another object holds setenv.
- Sample commands: @setenv_moonelevation:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_moonelevation`

- Name and aliases: getenv_moonelevation
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_moonelevation=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value moonelevation.
- Sample commands: @getenv_moonelevation=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_eastangle`

- Name and aliases: setenv_eastangle
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_eastangle:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value eastangle. Blocked while another object holds setenv.
- Sample commands: @setenv_eastangle:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_eastangle`

- Name and aliases: getenv_eastangle
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_eastangle=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value eastangle.
- Sample commands: @getenv_eastangle=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunmoonposition`

- Name and aliases: setenv_sunmoonposition
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunmoonposition:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunmoonposition. Blocked while another object holds setenv.
- Sample commands: @setenv_sunmoonposition:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunmoonposition`

- Name and aliases: getenv_sunmoonposition
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunmoonposition=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunmoonposition.
- Sample commands: @getenv_sunmoonposition=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_cloud`

- Name and aliases: setenv_cloud
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_cloud:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value cloud. Blocked while another object holds setenv.
- Sample commands: @setenv_cloud:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_cloud`

- Name and aliases: getenv_cloud
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_cloud=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value cloud.
- Sample commands: @getenv_cloud=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `setenv_sunmooncolor`

- Name and aliases: setenv_sunmooncolor
- Origin: RLVa-only
- Types: force
- Syntax: `@setenv_sunmooncolor:Name=force`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Sets environment value sunmooncolor. Blocked while another object holds setenv.
- Sample commands: @setenv_sunmooncolor:Name=force
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary

## `getenv_sunmooncolor`

- Name and aliases: getenv_sunmooncolor
- Origin: RLVa-only
- Types: reply
- Syntax: `@getenv_sunmooncolor=1234`
- Options and defaults: see Firestorm RLVa
- RLVa behavior and host effect: Reads environment value sunmooncolor.
- Sample commands: @getenv_sunmooncolor=1234
- Expected success result: command accepted
- Expected failure cases: syntax, option, param, unknown, lock, unheld behaviour
- Listed by `@getcommand`: no
- Flags: out-of-dictionary
