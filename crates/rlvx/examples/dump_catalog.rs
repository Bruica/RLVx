use rlvx::dictionary::firestorm_entries;
use rlvx::types::BhvrFlags;

fn main() {
    for entry in firestorm_entries() {
        let mut flags = Vec::new();
        if entry.flags.contains(BhvrFlags::STRICT) {
            flags.push("strict");
        }
        if entry.flags.contains(BhvrFlags::EXPERIMENTAL) {
            flags.push("experimental");
        }
        if entry.flags.contains(BhvrFlags::SYNONYM) {
            flags.push("synonym");
        }
        if entry.flags.contains(BhvrFlags::DEPRECATED) {
            flags.push("deprecated");
        }
        println!(
            "{} {} {}",
            entry.name,
            entry.param_type.as_fixture(),
            flags.join(",")
        );
    }
}
