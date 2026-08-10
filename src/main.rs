mod outcome;
mod registrar;
mod schedule;
mod selectors;
mod wait;

use anyhow::{Context, Result};
use std::{path, env};
use std::time::{Duration, Instant};
use thirtyfour::PageLoadStrategy;
use thirtyfour::prelude::*;
use tracing_subscriber::EnvFilter;

use outcome::Outcome;
use schedule::Course;

const BASE_URL: &str = "https://testregistrar.nu.edu.kz";
const LINK_ATTEMPTS: u32 = 5;
const ADD_ATTEMPTS: u32 = 3;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("reg_oxide=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let email = env::var("REG_EMAIL").context("REG_EMAIL is not set")?;
    let password = env::var("REG_PASSWORD").context("REG_PASSWORD is not set")?;

    let courses = schedule::load(path::Path::new("schedule.txt"))?;
    if courses.is_empty() {
        anyhow::bail!("schedule.txt lists no courses");
    }
    tracing::info!(count = courses.len(), "loaded schedule");

    let driver = launch().await?;
    let started = Instant::now();

    let results = run(&driver, &courses, &email, &password).await;
    driver.quit().await.ok();

    let results = results?;
    report(&results, started.elapsed());

    let failed = results.iter().filter(|(_, o)| o.is_failure()).count();
    if failed > 0 {
        anyhow::bail!("{failed} course(s) failed");
    }
    Ok(())
}

async fn launch() -> Result<WebDriver> {
    let mut caps = DesiredCapabilities::chrome();
    if let Some(bin) = locate_chromium() {
        caps.set_binary(&bin.to_string_lossy())?;
    }

    let profile = path::PathBuf::from(env::var_os("HOME").unwrap_or_default())
        .join(".course-registration");
    caps.add_arg(&format!("--user-data-dir={}", profile.display()))?;
    caps.set_page_load_strategy(PageLoadStrategy::Eager)?;
    caps.add_arg("--disable-notifications")?;
    caps.add_experimental_option("excludeSwitches", vec!["enable-automation"])?;
    caps.add_experimental_option(
        "prefs",
        serde_json::json!({ "profile.managed_default_content_settings.images": 2 }),
    )?;

    let driver = WebDriver::managed(caps).await?;
    wait::disable_cache(&driver).await?;
    Ok(driver)
}

async fn run(
    driver: &WebDriver,
    courses: &[Course],
    email: &str,
    password: &str,
) -> Result<Vec<(String, Outcome)>> {
    driver.goto(format!("{BASE_URL}/user/login")).await?;
    registrar::login(driver, email, password).await?;
    registrar::open_course_registration(driver, LINK_ATTEMPTS).await?;

    let mut results = Vec::with_capacity(courses.len());

    for course in courses {
        let outcome = match registrar::add_course(driver, BASE_URL, course, ADD_ATTEMPTS).await {
            Ok(Some(reason)) => reason,
            Ok(None) => match registrar::select_and_register(driver, BASE_URL, course).await {
                Ok(o) => o,
                Err(e) => Outcome::Failed(format!("{e:#}")),
            },
            Err(e) => Outcome::Failed(format!("{e:#}")),
        };

        tracing::info!(course = %course.code, %outcome, "done");
        results.push((course.code.clone(), outcome));
    }

    Ok(results)
}

fn report(results: &[(String, Outcome)], elapsed: Duration) {
    let width = results.iter().map(|(c, _)| c.len()).max().unwrap_or(0);

    println!();
    for (code, outcome) in results {
        println!("{}  {code:<width$}  {outcome}", outcome.symbol());
    }

    let failed = results.iter().filter(|(_, o)| o.is_failure()).count();
    println!(
        "\n{} course(s) in {:.1}s, {failed} failed",
        results.len(),
        elapsed.as_secs_f64()
    );
}

fn locate_chromium() -> Option<path::PathBuf> {
    ["chromium", "chromium-browser", "google-chrome"]
        .into_iter()
        .find_map(|b| which::which(b).ok())
}
