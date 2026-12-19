//! How old the installed yt-dlp is.
//!
//! YouTube changes its site every few weeks and yt-dlp follows within days,
//! but distributions often take weeks or months to ship the new yt-dlp. With
//! an old one, songs start failing ("no audio or video data played", "confirm
//! you're not a bot") and it looks like pova is broken. yt-dlp's version is
//! its release date (`2026.10.21`), so pova can tell without going online.

use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::process::Command;

/// Older than this and pova suggests updating. Same as yt-dlp's own
/// "older than 90 days" warning (yt-dlp guarantees a stable release at least
/// every 90 days), which pova never shows: it runs yt-dlp with `--no-warnings`.
pub const STALE_AFTER_DAYS: i64 = 90;

/// The installed yt-dlp's version (`yt-dlp --version`), or None if it
/// couldn't be run.
pub async fn installed_version() -> Option<String> {
    let out = tokio::time::timeout(
        Duration::from_secs(10),
        Command::new("yt-dlp")
            .arg("--version")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !v.is_empty()).then_some(v)
}

/// Days since the release in `version` (`2026.10.21`, or a nightly
/// `2026.10.21.232930`), or None if it isn't a date.
pub fn age_days(version: &str, now: SystemTime) -> Option<i64> {
    let mut parts = version.trim().split('.');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if !(2000..3000).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let today = now.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64 / 86_400;
    Some(today - days_from_civil(y, m, d))
}

/// A yt-dlp old enough to be worth updating: `(version, age in days)`.
pub fn stale(version: &str, now: SystemTime) -> Option<(String, i64)> {
    age_days(version, now)
        .filter(|&age| age > STALE_AFTER_DAYS)
        .map(|age| (version.to_string(), age))
}

/// The startup notice for a stale yt-dlp.
pub fn notice(version: &str, age: i64) -> String {
    format!(
        "Your yt-dlp ({version}) is {} old. YouTube changes often and old versions stop \
         playing songs; update it if songs fail (see the README, \"Songs won't play\").",
        months(age)
    )
}

/// Added to a "Can't play" error while yt-dlp is stale.
pub fn hint(age: i64) -> String {
    format!(" (your yt-dlp is {} old; updating it usually fixes this)", months(age))
}

fn months(days: i64) -> String {
    match days / 30 {
        0 | 1 => format!("{days} days"),
        m if m < 24 => format!("{m} months"),
        m => format!("{} years", m / 12),
    }
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i64, m: i64, d: i64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs((days_from_civil(y, m, d) * 86_400 + 3600) as u64)
    }

    #[test]
    fn dates_count_from_the_epoch() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2024, 2, 29) + 1, days_from_civil(2024, 3, 1));
    }

    #[test]
    fn age_from_stable_and_nightly_versions() {
        let now = at(2026, 12, 19);
        assert_eq!(age_days("2026.10.21", now), Some(59));
        assert_eq!(age_days("2026.10.21.232930\n", now), Some(59));
        assert_eq!(age_days("2026.12.19", now), Some(0));
        assert_eq!(age_days("not-a-date", now), None);
        assert_eq!(age_days("2026.13.01", now), None);
    }

    #[test]
    fn stale_only_past_the_threshold() {
        let now = at(2026, 12, 19);
        assert_eq!(stale("2026.09.20", now), None); // 90 days
        assert_eq!(stale("2026.09.19", now), Some(("2026.09.19".into(), 91)));
        assert_eq!(stale("2024.04.09", now).map(|s| s.1 > 900), Some(true));
    }

    #[test]
    fn ages_read_naturally() {
        assert_eq!(months(45), "45 days");
        assert_eq!(months(61), "2 months");
        assert_eq!(months(400), "13 months");
        assert_eq!(months(900), "2 years");
        assert!(notice("2024.04.09", 900).contains("is 2 years old"));
    }
}
