//! Writes `assets/town.mesh` from `src/shapes.rs`, `assets/people.mesh` from `src/people.rs`,
//! `assets/details.mesh` from `src/details.rs` and `assets/tunnels.mesh` from
//! `src/areas/underground/`.

fn main() -> std::io::Result<()> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/");
    std::fs::write(format!("{folder}town.mesh"), parkour::shapes::text())?;
    std::fs::write(format!("{folder}people.mesh"), parkour::people::text())?;
    std::fs::write(format!("{folder}details.mesh"), parkour::details::text())?;
    std::fs::write(format!("{folder}tunnels.mesh"), parkour::areas::underground::text())
}
