mod schedule;

use std::path::Path;

fn main() -> anyhow::Result<()> {
    let courses = schedule::load(Path::new("./schedule.txt"))?;
    for c in &courses {
        println!("{} => {:?}", c.code, c.sections);
    }

    Ok(())
}
