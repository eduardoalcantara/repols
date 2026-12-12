//! Status por dias. Puro: a data de "agora" entra como parâmetro.

use crate::domain::{RepoStatus, TaskCounts};

/// Escolhe o status e a data que a lista mostra.
///
/// `own_updated_at` vazio cai no último commit. Sem os dois, o status é `NO INFO`.
pub fn derive(
    own_updated_at: Option<&str>,
    last_commit: Option<&str>,
    tasks: TaskCounts,
    custom: Option<&str>,
    now_unix: i64,
) -> (RepoStatus, Option<String>) {
    let chosen = nonempty(own_updated_at)
        .or_else(|| nonempty(last_commit))
        .map(str::to_string);

    if let Some(text) = nonempty(custom) {
        return (RepoStatus::Custom(text.to_string()), chosen);
    }

    let Some(stamp) = chosen else {
        return (RepoStatus::NoInfo, None);
    };

    if tasks.done > 0 && tasks.todo == 0 && tasks.doing == 0 {
        return (RepoStatus::NoTasks, Some(stamp));
    }

    let Some(then) = parse_unix(&stamp) else {
        return (RepoStatus::NoInfo, None);
    };

    (from_age(age_days(then, now_unix)), Some(stamp))
}

fn nonempty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

fn from_age(age: i64) -> RepoStatus {
    if age <= 7 {
        RepoStatus::Active
    } else if age <= 31 {
        RepoStatus::Late
    } else if age <= 180 {
        RepoStatus::Inactive
    } else {
        RepoStatus::Forgotten
    }
}

fn age_days(then: i64, now: i64) -> i64 {
    let delta = now - then;
    if delta <= 0 { 0 } else { delta / 86400 }
}

fn parse_unix(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.len() < 10 {
        return None;
    }
    let year: i32 = s.get(0..4)?.parse().ok()?;
    if s.as_bytes().get(4) != Some(&b'-') || s.as_bytes().get(7) != Some(&b'-') {
        return None;
    }
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let (hour, minute, second, rest) = if s.len() >= 19
        && matches!(s.as_bytes().get(10), Some(b'T') | Some(b' '))
        && s.as_bytes().get(13) == Some(&b':')
        && s.as_bytes().get(16) == Some(&b':')
    {
        let hour: u32 = s.get(11..13)?.parse().ok()?;
        let minute: u32 = s.get(14..16)?.parse().ok()?;
        let second: u32 = s.get(17..19)?.parse().ok()?;
        (hour, minute, second, s.get(19..).unwrap_or(""))
    } else {
        (0, 0, 0, s.get(10..).unwrap_or(""))
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let offset = parse_offset(rest)?;
    let days = days_from_civil(year, month, day);
    let local = days * 86400 + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second);
    Some(local - offset)
}

fn parse_offset(rest: &str) -> Option<i64> {
    let rest = rest.trim();
    let rest = if let Some(fraction) = rest.strip_prefix('.') {
        let digits = fraction
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(fraction.len());
        fraction.get(digits..).unwrap_or("")
    } else {
        rest
    };
    let rest = rest.trim();
    if rest.is_empty() || rest.eq_ignore_ascii_case("Z") {
        return Some(0);
    }
    let (sign, body) = if let Some(body) = rest.strip_prefix('+') {
        (1, body)
    } else if let Some(body) = rest.strip_prefix('-') {
        (-1, body)
    } else {
        return None;
    };
    let (hour, minute) = if let Some((hour, minute)) = body.split_once(':') {
        (hour.parse::<i64>().ok()?, minute.parse::<i64>().ok()?)
    } else if body.len() == 4 {
        (body.get(0..2)?.parse().ok()?, body.get(2..4)?.parse().ok()?)
    } else {
        return None;
    };
    Some(sign * (hour * 3600 + minute * 60))
}

fn days_from_civil(mut year: i32, month: u32, day: u32) -> i64 {
    year -= i32::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = (year - era * 400) as u64;
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * u64::from(shifted) + 2) / 5 + u64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era as i64 * 146097 + day_of_era as i64 - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_767_225_600;

    fn stamp_days_before(days: i64) -> String {
        format_unix(NOW - days * 86400)
    }

    fn format_unix(unix: i64) -> String {
        let days = unix.div_euclid(86400);
        let secs = unix.rem_euclid(86400);
        let (year, month, day) = civil_from_days(days);
        let hour = secs / 3600;
        let minute = (secs % 3600) / 60;
        let second = secs % 60;
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
    }

    fn civil_from_days(mut z: i64) -> (i32, u32, u32) {
        z += 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = (z - era * 146097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (y as i32 + i32::from(m <= 2), m as u32, d as u32)
    }

    fn plain(tasks: TaskCounts) -> (RepoStatus, Option<String>) {
        derive(None, None, tasks, None, NOW)
    }

    #[test]
    fn unix_epoch_parses() {
        assert_eq!(parse_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_unix("2026-01-01T00:00:00Z"), Some(NOW));
        assert_eq!(parse_unix("2026-01-01T00:00:00-03:00"), Some(NOW + 3 * 3600));
    }

    #[test]
    fn day_boundaries() {
        let tasks = TaskCounts { todo: 1, doing: 0, done: 0 };
        for (days, expected) in [
            (0, RepoStatus::Active),
            (7, RepoStatus::Active),
            (8, RepoStatus::Late),
            (31, RepoStatus::Late),
            (32, RepoStatus::Inactive),
            (180, RepoStatus::Inactive),
            (181, RepoStatus::Forgotten),
        ] {
            let stamp = stamp_days_before(days);
            let (status, shown) = derive(Some(&stamp), None, tasks, None, NOW);
            assert_eq!(status, expected, "dias {days}");
            assert_eq!(shown.as_deref(), Some(stamp.as_str()));
        }
    }

    #[test]
    fn empty_field_falls_back_to_last_commit_and_no_info_without_either() {
        let tasks = TaskCounts { todo: 1, doing: 0, done: 0 };
        let commit = stamp_days_before(1);
        let (status, shown) = derive(Some("  "), Some(&commit), tasks, None, NOW);
        assert_eq!(status, RepoStatus::Active);
        assert_eq!(shown.as_deref(), Some(commit.as_str()));

        let (missing, shown) = plain(tasks);
        assert_eq!(missing, RepoStatus::NoInfo);
        assert!(shown.is_none());
    }

    #[test]
    fn no_tasks_and_custom() {
        let done = TaskCounts { todo: 0, doing: 0, done: 3 };
        let stamp = stamp_days_before(0);
        let (status, _) = derive(Some(&stamp), None, done, None, NOW);
        assert_eq!(status, RepoStatus::NoTasks);

        let (custom, _) = derive(Some(&stamp), None, done, Some("HOLD"), NOW);
        assert_eq!(custom, RepoStatus::Custom("HOLD".to_string()));

        let open = TaskCounts { todo: 1, doing: 0, done: 2 };
        let (still, _) = derive(Some(&stamp), None, open, None, NOW);
        assert_eq!(still, RepoStatus::Active);
    }
}
