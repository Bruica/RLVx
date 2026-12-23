use rlvx::{Engine, FakeHost, Host};
use std::env;

fn main() {
    let mut host = FakeHost::fixture();
    let mut engine = Engine::new(true);
    let message = env::args().nth(1).unwrap_or_else(|| "@version=1234".into());
    let results = engine.process_owner_say(&mut host, "object-a", &message);
    for result in results {
        println!("{result:?}");
    }
    for (channel, text) in host.last_replies() {
        println!("{channel}: {text}");
    }
}
