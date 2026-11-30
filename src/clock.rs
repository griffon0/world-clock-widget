//! 시간대 변환, 표시 문자열, 한국 기준 시차, 해의 고도 계산

use chrono::{DateTime, Datelike, NaiveDateTime, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Tz;

pub struct City {
    pub name_ko: &'static str,
    pub name_en: &'static str,
    pub flag: Flag,
    pub tz: Tz,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Clone, Copy)]
pub enum Flag {
    Kr,
    Hu,
    Us,
}

pub const CITIES: [City; 3] = [
    City { name_ko: "한국", name_en: "Seoul", flag: Flag::Kr, tz: chrono_tz::Asia::Seoul, lat: 37.57, lon: 126.98 },
    City { name_ko: "헝가리", name_en: "Tata", flag: Flag::Hu, tz: chrono_tz::Europe::Budapest, lat: 47.65, lon: 18.32 },
    City { name_ko: "미국 동부", name_en: "New Jersey", flag: Flag::Us, tz: chrono_tz::America::New_York, lat: 40.74, lon: -74.17 },
];

pub struct CityView {
    pub date: String,   // "11. 30. (월)"
    pub ampm: String,   // "오전" / "오후"
    pub time: String,   // "10:20"
    pub offset: String, // "(-8h)", "(-1d -14h)", 한국은 ""
    pub is_day: bool,
}

fn weekday_ko(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "월",
        Weekday::Tue => "화",
        Weekday::Wed => "수",
        Weekday::Thu => "목",
        Weekday::Fri => "금",
        Weekday::Sat => "토",
        Weekday::Sun => "일",
    }
}

fn local(tz: Tz, now: DateTime<Utc>) -> NaiveDateTime {
    tz.from_utc_datetime(&now.naive_utc()).naive_local()
}

/// 한국 시간 기준 시차. 날짜가 다르면 날짜 차이를 앞에 붙인다.
pub fn offset_text(tz: Tz, now: DateTime<Utc>) -> String {
    if tz == chrono_tz::Asia::Seoul {
        return String::new();
    }
    let a = local(tz, now);
    let k = local(chrono_tz::Asia::Seoul, now);
    let mins = (a - k).num_minutes();
    let days = (a.date() - k.date()).num_days();
    let h = mins / 60;
    let m = (mins % 60).abs();
    let mut s = format!("{}{}h", if h >= 0 { "+" } else { "" }, h);
    if m != 0 {
        s.push_str(&format!("{m}m"));
    }
    if days != 0 {
        s = format!("{}{}d {}", if days > 0 { "+" } else { "" }, days, s);
    }
    format!("({s})")
}

pub fn view(city: &City, now: DateTime<Utc>) -> CityView {
    let t = local(city.tz, now);
    let h24 = t.hour();
    let h12 = match h24 % 12 {
        0 => 12,
        h => h,
    };
    CityView {
        date: format!("{}. {}. ({})", t.month(), t.day(), weekday_ko(t.weekday())),
        ampm: if h24 < 12 { "오전" } else { "오후" }.to_string(),
        time: format!("{}:{:02}", h12, t.minute()),
        offset: offset_text(city.tz, now),
        is_day: sun_elevation(now, city.lat, city.lon) > -0.833,
    }
}

/// 태양 고도(도). 일출/일몰 기준은 -0.833°.
pub fn sun_elevation(now: DateTime<Utc>, lat: f64, lon: f64) -> f64 {
    let r = std::f64::consts::PI / 180.0;
    let n = now.timestamp_millis() as f64 / 86_400_000.0 + 2_440_587.5 - 2_451_545.0;
    let l = (280.46 + 0.985_647_4 * n).rem_euclid(360.0);
    let g = (357.528 + 0.985_600_3 * n) * r;
    let lam = (l + 1.915 * g.sin() + 0.02 * (2.0 * g).sin()) * r;
    let eps = (23.439 - 4e-7 * n) * r;
    let ra = (eps.cos() * lam.sin()).atan2(lam.cos());
    let dec = (eps.sin() * lam.sin()).asin();
    let gmst = (18.697_374_558 + 24.065_709_824_419_08 * n).rem_euclid(24.0);
    let ha = (gmst * 15.0 + lon) * r - ra;
    let el = ((lat * r).sin() * dec.sin() + (lat * r).cos() * dec.cos() * ha.cos()).asin();
    el / r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets() {
        // 2026-11-30 10:20 KST = 01:20 UTC
        let now = Utc.with_ymd_and_hms(2026, 11, 30, 1, 20, 0).unwrap();
        assert_eq!(offset_text(chrono_tz::Europe::Budapest, now), "(-8h)");
        assert_eq!(offset_text(chrono_tz::America::New_York, now), "(-1d -14h)");
        // 여름(서머타임): 2026-07-01 15:00 KST = 06:00 UTC
        let s = Utc.with_ymd_and_hms(2026, 7, 1, 6, 0, 0).unwrap();
        assert_eq!(offset_text(chrono_tz::Europe::Budapest, s), "(-7h)");
        assert_eq!(offset_text(chrono_tz::America::New_York, s), "(-13h)");
    }

    #[test]
    fn day_night() {
        let now = Utc.with_ymd_and_hms(2026, 11, 30, 1, 20, 0).unwrap();
        assert!(sun_elevation(now, 37.57, 126.98) > 0.0); // 서울 오전
        assert!(sun_elevation(now, 47.65, 18.32) < 0.0); // 타타 새벽 2시
        assert!(sun_elevation(now, 40.74, -74.17) < 0.0); // 뉴저지 저녁 8시
    }
}
