//! Says where the lines of the underground go: `cargo run -q --release --example plan`, a leg to a
//! line, each with what gets one there, where it ends on the island and how far it is.

use parkour::town::town;
use parkour::areas::Area;

fn main() {
    let name = std::env::args().nth(1);
    for flow in town().flows.iter().filter(|flow| flow.area == Area::Underground && name.as_ref().is_none_or(|name| flow.name.contains(name.as_str()))) {
        let mut from = flow.from;
        let mut far = 0.0;
        println!("{} from {:.0},{:.0},{:.0}", flow.name, from.x, from.y, from.z);
        for (k, (by, to)) in flow.legs.iter().enumerate() {
            let long = (*to - from).ground().length();
            far += long;
            println!("  {k:2} {by:?} {long:.0} to {:.0},{:.0},{:.0}  ({far:.0})", to.x, to.y, to.z);
            from = *to;
        }
    }
}
