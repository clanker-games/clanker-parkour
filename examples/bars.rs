//! Says what bars were found on the island: `cargo run -q --release --example bars`.

use engine::prelude::*;
use parkour::areas::Area;
use parkour::town::town;

fn main() {
    let areas = std::iter::once(None).chain(Area::ALL.into_iter().map(Some));
    for area in areas {
        let bars: Vec<_> = (town().ledges.bars().iter()).filter(|bar| Area::of(bar.at(bar.length * 0.5).ground()) == area).collect();
        let name = area.map_or("the street and between".to_string(), |area| format!("{area:?}"));
        println!("{name}: {} bars", bars.len());
        let middle = area.map_or(Vec2::ZERO, Area::at);
        for bar in bars {
            let (a, b) = (bar.a.ground() - middle, bar.b.ground() - middle);
            println!("  {:.0},{:.0} to {:.0},{:.0}, {:.0} up, {:.1} wide", a.x, a.y, b.x, b.y, bar.a.z, bar.wide);
        }
    }
}
