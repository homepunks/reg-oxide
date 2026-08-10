use anyhow::{Context, Result};
use std::time::Duration;
use thirtyfour::prelude::*;

use crate::outcome::Outcome;
use crate::schedule::Course;
use crate::selectors;
use crate::wait;

const FIELD_TIMEOUT: Duration = Duration::from_secs(10);
const LOGIN_PROBE: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(250);
const RESULT_TIMEOUT: Duration = Duration::from_secs(5);
const DIALOG_TIMEOUT: Duration = Duration::from_millis(800);

pub async fn login(driver: &WebDriver, email: &str, password: &str) -> Result<()> {
    let user = driver
        .query(selectors::username_field())
        .wait(LOGIN_PROBE, POLL)
        .first_opt()
        .await?;

    let Some(user) = user else {
        tracing::info!("already authenticated");
        return Ok(());
    };

    user.send_keys(email).await.context("typing email")?;

    driver
        .query(selectors::password_field())
        .wait(FIELD_TIMEOUT, POLL)
        .first()
        .await
        .context("password field never appeared")?
        .send_keys(password)
        .await
        .context("typing password")?;

    driver
        .query(selectors::submit_button())
        .wait(FIELD_TIMEOUT, POLL)
        .and_clickable()
        .first()
        .await
        .context("submit button never appeared")?
        .click()
        .await
        .context("clicking submit")?;

    Ok(())
}

pub async fn open_course_registration(driver: &WebDriver, attempts: u32) -> Result<()> {
    wait::find_or_refresh(
        driver,
        selectors::course_registration_link(),
        attempts,
        Duration::from_secs(1),
    )
    .await
    .context("Course registration link never appeared")?
    .click()
    .await
    .context("clicking Course registration")?;

    Ok(())
}

pub async fn add_course(
    driver: &WebDriver,
    base_url: &str,
    course: &Course,
    attempts: u32,
) -> Result<Option<Outcome>> {
    for _ in 0..attempts.max(1) {
        driver
            .goto(format!("{base_url}/my-registrar/course-registration"))
            .await?;

        driver
            .query(selectors::search_input())
            .wait(FIELD_TIMEOUT, POLL)
            .first()
            .await
            .context("search box never appeared")?
            .send_keys(&course.code)
            .await?;

        driver
            .query(selectors::search_button())
            .wait(FIELD_TIMEOUT, POLL)
            .and_clickable()
            .first()
            .await
            .context("search button never appeared")?
            .click()
            .await?;

        let rendered = driver
            .query(selectors::open_badge())
            .or(selectors::already_selected())
            .or(selectors::already_registered())
            .or(selectors::no_priority())
            .or(selectors::instructor_permission())
            .wait(RESULT_TIMEOUT, POLL)
            .first_opt()
            .await?;

        if rendered.is_none() {
            continue;
        }

        if let Some(reason) = classify(driver).await? {
            return Ok(Some(reason));
        }

        let Some(open) = driver
            .query(selectors::open_badge())
            .nowait()
            .and_clickable()
            .first_opt()
            .await?
        else {
            continue;
        };
        open.click().await?;

        if let Some(add) = driver
            .query(selectors::add_to_selected())
            .wait(RESULT_TIMEOUT, POLL)
            .and_clickable()
            .first_opt()
            .await?
        {
            add.click().await?;
            return Ok(None);
        }
    }

    Ok(Some(Outcome::Closed))
}

async fn classify(driver: &WebDriver) -> Result<Option<Outcome>> {
    for (by, outcome) in [
        (selectors::already_registered(), Outcome::AlreadyRegistered),
        (selectors::already_selected(), Outcome::AlreadySelected),
        (selectors::no_priority(), Outcome::NoPriority),
        (
            selectors::instructor_permission(),
            Outcome::InstructorPermission,
        ),
    ] {
        if driver.query(by).nowait().exists().await? {
            return Ok(Some(outcome));
        }
    }
    Ok(None)
}

pub async fn select_and_register(
    driver: &WebDriver,
    base_url: &str,
    course: &Course,
) -> Result<Outcome> {
    driver
        .goto(format!(
            "{base_url}/my-registrar/course-registration/selected"
        ))
        .await?;

    wait::find_or_refresh(
        driver,
        selectors::course_chip(&course.code_upper()),
        4,
        Duration::from_secs(3),
    )
    .await
    .context("course never appeared in the selected-courses sidebar")?
    .click()
    .await?;

    for (&kind, number) in &course.sections {
        let value = course
            .section_value(kind)
            .expect("kind came from this course");

        match driver
            .query(selectors::section_input(&value, kind.name_fragment()))
            .wait(RESULT_TIMEOUT, POLL)
            .and_clickable()
            .first_opt()
            .await?
        {
            Some(el) => el
                .click()
                .await
                .with_context(|| format!("clicking {} {value}", kind.name_fragment()))?,
            None => tracing::warn!(kind = kind.name_fragment(), %number, "section not found"),
        }
    }

    let Some(register) = driver
        .query(selectors::register_button())
        .wait(RESULT_TIMEOUT, POLL)
        .and_clickable()
        .first_opt()
        .await?
    else {
        return Ok(Outcome::Failed("register button never appeared".into()));
    };
    register.click().await?;

    let appeared = driver
        .query(selectors::waitlist_accept())
        .or(selectors::dialog_close())
        .wait(DIALOG_TIMEOUT, POLL)
        .first_opt()
        .await?
        .is_some();

    if !appeared {
        return Ok(Outcome::Registered);
    }

    let waitlisted = match driver
        .query(selectors::waitlist_accept())
        .nowait()
        .and_clickable()
        .first_opt()
        .await?
    {
        Some(accept) => {
            accept.click().await?;
            true
        }
        None => false,
    };

    if let Some(close) = driver
        .query(selectors::dialog_close())
        .wait(DIALOG_TIMEOUT, POLL)
        .and_clickable()
        .first_opt()
        .await?
    {
        close.click().await?;
    }

    Ok(if waitlisted {
        Outcome::Waitlisted
    } else {
        Outcome::Registered
    })
}
