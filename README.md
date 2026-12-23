# RLVx (RLV Extended)

RLVx is a standalone LGPL 2.1 Rust library that implements the current Firestorm RLVa command set. The engine, command catalog, and fake-host tests are in place. A live Firestorm check, Aurora wiring, and C/C# bindings come later.

Reported versions match Firestorm: RLV 3.4.3 / RLVa 2.4.2, implementation id 13.

## Layout

- `crates/rlvx`: library crate
- `docs/commands.md`: every pre-extension command
- `docs/rlv-only.md`: classic RLV names that RLVa leaves unknown
- `docs/viewer.md`: how a viewer implements `Host` and calls the engine
- `NOTES.md`: project notes

## Use

```rust
use rlvx::{Engine, FakeHost};

let mut host = FakeHost::fixture();
let mut engine = Engine::new(true);
engine.process_owner_say(&mut host, "object-a", "@sit=n,@version=1234");
assert!(!engine.can_sit());
```

A viewer implements `Host` for sit, wear, teleport, replies, inventory, and camera. After each command, the viewer asks the engine before acting. See `docs/viewer.md` for the host methods and query list.

Feed `@` strings with the example binary:

```text
cargo run -p rlvx --example feed -- "@version=1234"
```

## Tests

```text
cargo test
```

## License

Copyright (c) 2026 RLVx contributors.

RLVx is licensed under the GNU Lesser General Public License, version 2.1
only. See `LICENSE`.

This crate ports RestrainedLove / RLVa command behavior from Kitty Barnett's
RLVa and the Firestorm viewer sources. Those sources stay under LGPL 2.1.
Kitty Barnett, Firestorm, and Linden Lab copyright notices are kept in
`NOTICE`. Source files were rewritten in Rust for RLVx in 2026.
