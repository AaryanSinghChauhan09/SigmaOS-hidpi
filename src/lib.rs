#![forbid(unsafe_code)]
//! SigmaOS-hidpi — HiDPI scaling audit.
//!
//! Collects DPI evidence from Xft, GNOME text scaling, Qt/GTK
//! env vars, and computes consistency findings.

/// Collected DPI evidence.
#[derive(Debug, Clone, Default)]
pub struct DpiReport {
    pub xft_dpi: Option<u32>,
    pub text_scaling: Option<f64>,
    pub qt_scale: Option<String>,
    pub qt_auto: Option<String>,
    pub gdk_scale: Option<u32>,
    pub gdk_dpi_scale: Option<f64>,
    pub session_type: Option<String>,
    pub findings: Vec<String>,
}

/// Parse xrdb output for Xft.dpi.
pub fn parse_xft_dpi(xrdb: &str) -> Option<u32> {
    for line in xrdb.lines() {
        let l = line.trim();
        if l.starts_with("Xft.dpi:") {
            return l
                .split(':')
                .nth(1)?
                .trim()
                .trim_end_matches('.')
                .parse()
                .ok();
        }
    }
    None
}

/// Live xrdb Xft.dpi.
pub fn live_xft_dpi() -> Option<u32> {
    let out = std::process::Command::new("xrdb")
        .args(["-query"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_xft_dpi(&String::from_utf8_lossy(&out.stdout))
}

/// GNOME text-scaling-factor via gsettings.
pub fn live_text_scaling() -> Option<f64> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "text-scaling-factor"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

fn env_opt(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn env_u32(name: &str) -> Option<u32> {
    env_opt(name)?.parse().ok()
}

/// Collect live report from the session.
pub fn collect() -> DpiReport {
    let mut r = DpiReport {
        xft_dpi: live_xft_dpi(),
        text_scaling: live_text_scaling(),
        qt_scale: env_opt("QT_SCALE_FACTOR"),
        qt_auto: env_opt("QT_AUTO_SCREEN_SCALE_FACTOR"),
        gdk_scale: env_u32("GDK_SCALE"),
        gdk_dpi_scale: env_opt("GDK_DPI_SCALE").and_then(|v| v.parse().ok()),
        session_type: env_opt("XDG_SESSION_TYPE"),
        findings: vec![],
    };
    // findings
    if let Some(d) = r.xft_dpi {
        if d > 120 && r.text_scaling.unwrap_or(1.0) > 1.0 {
            r.findings
                .push("double scaling: Xft.dpi HiDPI + text-scaling-factor >1".into());
        }
        if d < 96 {
            r.findings.push(format!("Xft.dpi {d} below 96 baseline"));
        }
    }
    if let (Some(q), Some(a)) = (&r.qt_scale, &r.qt_auto) {
        if q != "1" && a == "1" {
            r.findings
                .push("QT_SCALE_FACTOR set while QT_AUTO_SCREEN_SCALE_FACTOR=1".into());
        }
    }
    if r.session_type.as_deref() == Some("wayland") && r.xft_dpi.is_some() {
        r.findings
            .push("X11 Xft.dpi set under Wayland session (may be ignored)".into());
    }
    r
}

/// Effective scale factor estimate (1.0 = 96dpi baseline).
pub fn effective_scale(r: &DpiReport) -> f64 {
    let mut s: f64 = 1.0;
    if let Some(d) = r.xft_dpi {
        s = s.max(d as f64 / 96.0);
    }
    if let Some(t) = r.text_scaling {
        s *= t;
    }
    if let Some(q) = &r.qt_scale {
        if let Ok(v) = q.parse::<f64>() {
            s = s.max(v);
        }
    }
    if let Some(g) = r.gdk_scale {
        s = s.max(g as f64);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_dpi() {
        assert_eq!(parse_xft_dpi("Xft.dpi: 192\nXft.antialias: 1"), Some(192));
        assert_eq!(parse_xft_dpi("Xft.dpi:96"), Some(96));
        assert_eq!(parse_xft_dpi("Xft.dpi: 144.5"), None); // u32 parse fails on .5
        assert_eq!(parse_xft_dpi("nothing"), None);
    }

    #[test]
    fn effective_scale_math() {
        let r = DpiReport {
            xft_dpi: Some(192),
            text_scaling: Some(1.0),
            ..Default::default()
        };
        assert!((effective_scale(&r) - 2.0).abs() < 0.01);
        let r2 = DpiReport {
            gdk_scale: Some(2),
            ..Default::default()
        };
        assert!((effective_scale(&r2) - 2.0).abs() < 0.01);
    }
}
