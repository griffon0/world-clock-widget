//! 위젯 디자인을 SVG로 만들고 resvg로 픽셀에 그린다.

use crate::clock::{self, City, Flag};
use chrono::{DateTime, Utc};
use resvg::{tiny_skia, usvg};
use std::fmt::Write;

/// 논리 크기: 40mm x 60mm @ 96 DPI
pub const W: f64 = 151.0;
pub const H: f64 = 227.0;
const CELL: f64 = H / 3.0;
const RADIUS: f64 = 10.0;

struct Theme {
    bg: &'static str,
    fg: &'static str,
    sub: &'static str,
}
const DAY: Theme = Theme { bg: "#CFE6FA", fg: "#0C447C", sub: "#185FA5" };
const NIGHT: Theme = Theme { bg: "#3B3D44", fg: "#FFFFFF", sub: "#CAC8C0" };

const FONT: &str = "'Malgun Gothic', 'Apple SD Gothic Neo', 'Noto Sans CJK KR', 'Noto Sans KR', sans-serif";

/// 배경 별: (x, y, 반지름, 위상)
const BG_STARS: [(f64, f64, f64, f64); 8] = [
    (12.0, 27.0, 0.6, 0.0),
    (38.0, 23.0, 0.5, 0.37),
    (64.0, 31.0, 0.6, 0.74),
    (92.0, 24.0, 0.45, 1.11),
    (80.0, 43.0, 0.5, 1.48),
    (104.0, 47.0, 0.45, 1.85),
    (143.0, 58.0, 0.5, 2.22),
    (139.0, 71.0, 0.4, 2.59),
];

pub struct Renderer {
    opt: usvg::Options<'static>,
}

impl Renderer {
    pub fn new() -> Self {
        let mut opt = usvg::Options::default();
        opt.fontdb_mut().load_system_fonts();
        opt.font_family = "sans-serif".into();
        Self { opt }
    }

    /// `t` = 애니메이션용 초 단위 시간
    pub fn render(&self, now: DateTime<Utc>, t: f64, pw: u32, ph: u32) -> Option<tiny_skia::Pixmap> {
        let svg = build_svg(now, t);
        let tree = usvg::Tree::from_str(&svg, &self.opt).ok()?;
        let mut pm = tiny_skia::Pixmap::new(pw.max(1), ph.max(1))?;
        let tf = tiny_skia::Transform::from_scale(pw as f32 / W as f32, ph as f32 / H as f32);
        resvg::render(&tree, tf, &mut pm.as_mut());
        Some(pm)
    }
}

fn twinkle(t: f64, phase: f64) -> f64 {
    // 3초 주기로 0.25 ~ 1.0
    let x = ((t + phase) / 3.0) * std::f64::consts::TAU;
    0.25 + 0.75 * (0.5 - 0.5 * x.cos())
}

pub fn build_svg(now: DateTime<Utc>, t: f64) -> String {
    let mut s = String::with_capacity(16 * 1024);
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="{FONT}">
<defs>
<clipPath id="clip"><rect width="{W}" height="{H}" rx="{RADIUS}"/></clipPath>
<radialGradient id="gSun" cx="42%" cy="40%" r="60%"><stop offset="0" stop-color="#FFF6C8"/><stop offset=".45" stop-color="#FFD54A"/><stop offset="1" stop-color="#F59E0B"/></radialGradient>
<radialGradient id="gHalo" cx="50%" cy="50%" r="50%"><stop offset=".35" stop-color="#FFD54A" stop-opacity=".55"/><stop offset="1" stop-color="#FFD54A" stop-opacity="0"/></radialGradient>
<linearGradient id="gRay" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFC93C" stop-opacity="0"/><stop offset="1" stop-color="#FFB020"/></linearGradient>
<radialGradient id="gMoon" cx="35%" cy="35%" r="70%"><stop offset="0" stop-color="#FFFBEA"/><stop offset=".6" stop-color="#F6E7B0"/><stop offset="1" stop-color="#D9C27A"/></radialGradient>
<radialGradient id="gMGlow" cx="50%" cy="50%" r="50%"><stop offset=".4" stop-color="#FFF3C4" stop-opacity=".35"/><stop offset="1" stop-color="#FFF3C4" stop-opacity="0"/></radialGradient>
<mask id="mCres" maskUnits="userSpaceOnUse" x="0" y="0" width="100" height="100"><rect width="100" height="100" fill="#fff"/><circle cx="64" cy="38" r="27" fill="#000"/></mask>
</defs>
<g clip-path="url(#clip)">
"##
    );

    for (i, city) in clock::CITIES.iter().enumerate() {
        cell(&mut s, i, city, now, t);
    }
    for i in 1..3 {
        let y = CELL * i as f64;
        let _ = write!(s, r##"<rect x="0" y="{:.2}" width="{W}" height="0.6" fill="#FFFFFF" fill-opacity=".28"/>"##, y - 0.3);
    }
    s.push_str("</g></svg>");
    s
}

fn esc(x: &str) -> String {
    x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn cell(s: &mut String, i: usize, city: &City, now: DateTime<Utc>, t: f64) {
    let v = clock::view(city, now);
    let th = if v.is_day { &DAY } else { &NIGHT };
    let y0 = CELL * i as f64;
    let _ = write!(s, r##"<g transform="translate(0 {y0:.3})"><rect width="{W}" height="{:.3}" fill="{}"/>"##, CELL + 0.5, th.bg);

    // 밤/새벽: 배경 별
    if !v.is_day {
        for (x, y, r, p) in BG_STARS {
            let _ = write!(s, r##"<circle cx="{x}" cy="{y}" r="{r}" fill="#FFFFFF" fill-opacity="{:.2}"/>"##, twinkle(t, p));
        }
    }

    // 국기 (36x24 -> 16x10.67)
    let _ = write!(s, r##"<g transform="translate(7 6.5) scale(0.4444)">{}<rect width="36" height="24" rx="2" fill="none" stroke="#000" stroke-opacity=".25" stroke-width="1.1"/></g>"##, flag(city.flag));

    // 도시 이름: 한국(Seoul)
    let _ = write!(
        s,
        r##"<text x="27" y="15.6" font-size="11" letter-spacing="-0.3" fill="{}"><tspan font-weight="bold">{}</tspan><tspan>({})</tspan></text>"##,
        th.fg,
        esc(city.name_ko),
        esc(city.name_en)
    );

    // 날짜
    let _ = write!(s, r##"<text x="7" y="45.5" font-size="10" fill="{}">{}</text>"##, th.sub, esc(&v.date));

    // 해/달 아이콘 (100x100 -> 28x28)
    let _ = write!(s, r##"<g transform="translate(116 20) scale(0.28)">"##);
    if v.is_day {
        sun(s, t);
    } else {
        moon(s, t);
    }
    s.push_str("</g>");

    // 오전 10:20 (-8h)
    let _ = write!(
        s,
        r##"<text x="7" y="68.6" fill="{fg}"><tspan font-size="11" font-weight="bold" fill="{sub}">{}</tspan><tspan dx="3" font-size="19" font-weight="bold" letter-spacing="0.6">{}</tspan><tspan dx="3" font-size="10" letter-spacing="-0.2" fill="{sub}">{}</tspan></text>"##,
        esc(&v.ampm),
        esc(&v.time),
        esc(&v.offset),
        fg = th.fg,
        sub = th.sub
    );
    s.push_str("</g>\n");
}

fn sun(s: &mut String, t: f64) {
    let rot = (t / 60.0 * 360.0) % 360.0; // 60초에 한 바퀴
    let _ = write!(s, r##"<circle cx="50" cy="50" r="46" fill="url(#gHalo)"/><g transform="rotate({rot:.2} 50 50)">"##);
    for k in 0..12 {
        let _ = write!(s, r##"<path d="M50 4 L53.5 22 L46.5 22 Z" fill="url(#gRay)" transform="rotate({} 50 50)"/>"##, k * 30);
    }
    s.push_str(r##"</g><circle cx="50" cy="50" r="24" fill="url(#gSun)"/><circle cx="50" cy="50" r="24" fill="none" stroke="#F59E0B" stroke-opacity=".35"/>"##);
}

fn sparkle(s: &mut String, x: f64, y: f64, r: f64, o: f64) {
    let _ = write!(
        s,
        r##"<path d="M{x} {a} Q{x} {y} {b} {y} Q{x} {y} {x} {c} Q{x} {y} {d} {y} Q{x} {y} {x} {a}Z" fill="#FFFDF0" fill-opacity="{o:.2}"/>"##,
        a = y - r,
        b = x + r,
        c = y + r,
        d = x - r
    );
}

fn moon(s: &mut String, t: f64) {
    s.push_str(r##"<circle cx="46" cy="52" r="44" fill="url(#gMGlow)"/><g mask="url(#mCres)"><circle cx="46" cy="52" r="30" fill="url(#gMoon)"/><circle cx="34" cy="62" r="4.5" fill="#CDB46A" fill-opacity=".45"/><circle cx="27" cy="48" r="3" fill="#CDB46A" fill-opacity=".4"/><circle cx="42" cy="74" r="2.6" fill="#CDB46A" fill-opacity=".4"/></g>"##);
    sparkle(s, 82.0, 20.0, 7.0, twinkle(t, 0.0));
    sparkle(s, 90.0, 52.0, 4.5, twinkle(t, 1.2));
    sparkle(s, 70.0, 82.0, 3.5, twinkle(t, 2.1));
}

fn trigram(s: &mut String, x: f64, y: f64, a: f64) {
    let _ = write!(
        s,
        r##"<g transform="translate({x} {y}) rotate({a})" fill="#000"><rect x="-2.6" y="-2" width="5.2" height="0.9"/><rect x="-2.6" y="-0.45" width="5.2" height="0.9"/><rect x="-2.6" y="1.1" width="5.2" height="0.9"/></g>"##
    );
}

fn flag(f: Flag) -> String {
    let mut s = String::new();
    match f {
        Flag::Kr => {
            s.push_str(r##"<rect width="36" height="24" rx="2" fill="#fff"/><g transform="rotate(33.7 18 12)"><circle cx="18" cy="12" r="6" fill="#0047A0"/><path d="M12 12A6 6 0 0 1 24 12A3 3 0 0 1 18 12A3 3 0 0 0 12 12Z" fill="#CD2E3A"/></g>"##);
            trigram(&mut s, 10.1, 6.7, -56.3);
            trigram(&mut s, 25.9, 17.3, -56.3);
            trigram(&mut s, 25.9, 6.7, 56.3);
            trigram(&mut s, 10.1, 17.3, 56.3);
        }
        Flag::Hu => {
            s.push_str(r##"<rect width="36" height="8" fill="#CE2939"/><rect y="8" width="36" height="8" fill="#fff"/><rect y="16" width="36" height="8" fill="#477050"/>"##);
        }
        Flag::Us => {
            s.push_str(r##"<rect width="36" height="24" fill="#fff"/>"##);
            let sh = 24.0 / 13.0;
            for i in (0..13).step_by(2) {
                let _ = write!(s, r##"<rect y="{:.3}" width="36" height="{:.3}" fill="#B22234"/>"##, i as f64 * sh, sh);
            }
            s.push_str(r##"<rect width="15" height="12.92" fill="#3C3B6E"/>"##);
            for r in 0..4 {
                for c in 0..5 {
                    let _ = write!(s, r##"<circle cx="{:.2}" cy="{:.2}" r="0.6" fill="#fff"/>"##, 1.8 + c as f64 * 2.85, 1.8 + r as f64 * 3.1);
                }
            }
        }
    }
    s
}
