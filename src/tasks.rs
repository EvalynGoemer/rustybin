use tokio::time::{sleep_until, Instant};
use chrono::{Duration as ChronoDuration, Local, NaiveTime, Timelike};

use crate::routes;

pub async fn clear_pastes_midnight() {
    loop {
        let now = Local::now();

        let tomorrow = now.date_naive() + ChronoDuration::days(1);
        let next_midnight = tomorrow.and_time(NaiveTime::MIN);
        let duration_until_midnight = (next_midnight - now.naive_local())
        .to_std()
        .unwrap();

        sleep_until(Instant::now() + duration_until_midnight).await;

        println!("Deleting all pastes because it is midnight.");

        let mut counter = routes::paste::get_counter().lock().unwrap();
        *counter = 0;

        let mut pastes = routes::paste::get_pastes().lock().unwrap();
        pastes.clear();
    }
}

pub async fn check_pastes_hourly() {
    loop {
        let now = Local::now();

        let next_hour = now
        .with_minute(0)
        .and_then(|dt| dt.with_second(0))
        .and_then(|dt| dt.with_nanosecond(0))
        .unwrap()
        + ChronoDuration::hours(1);

        let duration_until_next_hour = (next_hour - now).to_std().unwrap();

        sleep_until(Instant::now() + duration_until_next_hour).await;

        println!("Deleting all pastes if there are too many.");

        let mut counter = routes::paste::get_counter().lock().unwrap();
            if *counter > 16000 {
            *counter = 0;

            let mut pastes = routes::paste::get_pastes().lock().unwrap();
            pastes.clear();
        }
    }
}
