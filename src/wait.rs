use std::time::Duration;
use thirtyfour::prelude::*;

const POLL_INTERVAL: Duration = Duration::from_millis(250);

pub async fn disable_cache(driver: &WebDriver) -> WebDriverResult<()> {
    let cdp = driver.cdp();
    cdp.send_raw("Network.enable", serde_json::json!({}))
        .await?;
    cdp.send_raw(
        "Network.setCacheDisabled",
        serde_json::json!({ "cacheDisabled": true }),
    )
    .await?;
    Ok(())
}

pub async fn find_or_refresh(
    driver: &WebDriver,
    by: By,
    attempts: u32,
    per_attempt: Duration,
) -> WebDriverResult<WebElement> {
    let attempts = attempts.max(1);
    let mut last_err = None;

    for attempt in 1..=attempts {
        match driver
            .query(by.clone())
            .wait(per_attempt, POLL_INTERVAL)
            .and_clickable()
            .first()
            .await
        {
            Ok(el) => return Ok(el),
            Err(e) => {
                last_err = Some(e);
                if attempt < attempts {
                    tracing::debug!(?by, attempt, "not found - refreshing");
                    driver.refresh().await?;
                }
            }
        }
    }

    Err(last_err.expect("loop runs at least once"))
}
