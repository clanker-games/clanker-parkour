//! Writes `assets/town.mesh` from `src/shapes.rs`.

fn main() -> std::io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/town.mesh");
    std::fs::write(path, parkour::shapes::text())
}
