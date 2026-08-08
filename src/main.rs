mod schedule;

use std::path;
use thirtyfour::prelude::*;

const URL: &str = "https://testregistrar.nu.edu.kz/user/login";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut caps = DesiredCapabilities::chrome();
    if let Some(bin) = locate_chromium() {
        caps.set_binary(&bin.to_string_lossy())?;
    }
    let driver = WebDriver::managed(caps).await?;

    driver.goto(URL).await?;
    println!("i'm at {}", driver.title().await?);

    driver.quit().await?;
    Ok(())
}

fn locate_chromium() -> Option<path::PathBuf> {
    ["chromium", "chromium-browser", "google-chrome"]
        .into_iter()
        .find_map(|b| which::which(b).ok())
}
