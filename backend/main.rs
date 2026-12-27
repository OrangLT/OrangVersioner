mod badge;
mod clean;
mod collect;
mod history;
mod http;
mod model;
mod render;
mod sources;
mod store;
mod version;

use std::env;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    match env::args().nth(1).as_deref() {
        Some("collect") => {
            // check, then build files
            collect::run()?;
            render::run()
        }
        // offline, saved data only
        Some("render") => render::run(),
        _ => bail!("usage: orangversioner collect | render"),
    }
}