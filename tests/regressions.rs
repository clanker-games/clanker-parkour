//! Every failure `sim fuzz` found, kept as a replay in `scripts/regressions/`, runs
//! under the per-step checks. A replay holds its input and its tuning, so one stops
//! fitting when a number is added to `tuning.toml`: give it the new number too.

use std::path::Path;

use engine::prelude::*;
use parkour::World;

#[test]
fn the_failures_kept_stay_fixed() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/regressions");
    let mut names: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    names.sort();
    assert!(!names.is_empty());
    for path in names {
        let text = std::fs::read_to_string(&path).unwrap();
        let replay = Replay::<World>::from_json(&text).unwrap_or_else(|error| panic!("{path:?}: {error:?}"));
        if let Err(failure) = check_per_step(&replay.run) {
            panic!("{path:?}: {failure:?}");
        }
    }
}
