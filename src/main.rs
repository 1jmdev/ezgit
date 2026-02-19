mod app;
mod git;
mod highlight;
mod ui;

use std::path::PathBuf;

use anyhow::Result;

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?);

    let mut app = app::App::new(path)?;
    app.run()
}
