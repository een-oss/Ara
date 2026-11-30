//! Evidence-limited desktop checks, not a system security certificate.
use ara_core_api::AraResult;
use ara_sentinel::{Baseline, HostSecurityFacts};
use std::path::Path;

#[cfg_attr(not(windows), allow(dead_code))]
fn windows_ports(text: &str, pid: u32) -> Vec<u16> {
    let mut ports: Vec<u16> = text
        .lines()
        .filter_map(|line| {
            let c: Vec<_> = line.split_whitespace().collect();
            if c.len() != 5
                || c[0] != "TCP"
                || c[3] != "LISTENING"
                || c[4].parse::<u32>().ok()? != pid
            {
                return None;
            }
            c[1].rsplit(':').next()?.parse().ok()
        })
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

#[cfg(windows)]
fn debugger() -> bool {
    unsafe { windows_sys::Win32::System::Diagnostics::Debug::IsDebuggerPresent() != 0 }
}
#[cfg(not(windows))]
fn debugger() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("TracerPid:"))
                .map(str::to_owned)
        })
        .and_then(|s| {
            s.split_whitespace()
                .nth(1)
                .and_then(|p| p.parse::<u32>().ok())
        })
        .is_some_and(|p| p != 0)
}

pub fn scan(home: &Path, arabic: bool) -> AraResult<String> {
    let now = ara_sentinel::snapshot(&home.join("models"))?;
    let baseline_path = home.join("integrity-baseline.json");
    let old: Option<Baseline> = std::fs::read(&baseline_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    let mut notes = Vec::new();
    let mut findings = if let Some(old) = old {
        ara_sentinel::integrity_findings(&old, &now)
    } else {
        std::fs::write(&baseline_path, serde_json::to_vec(&now).expect("baseline"))?;
        notes.push(if arabic { "تم تسجيل خط أساس محلي للمقارنة لاحقًا. هذا لا يثبت سلامة الملفات الأصلية." } else { "Local baseline recorded for future comparison. This does not prove the original files were safe." }.to_string());
        vec![]
    };
    let mut checks = vec![
        "model file integrity".to_string(),
        "build/debugger posture".into(),
    ];
    findings.extend(ara_sentinel::posture_findings(&HostSecurityFacts {
        app_debuggable: Some(cfg!(debug_assertions) || debugger()),
        ..Default::default()
    }));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let system = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let result = std::process::Command::new(Path::new(&system).join("System32/netstat.exe"))
            .args(["-ano", "-p", "tcp"])
            .creation_flags(0x08000000)
            .output();
        match result {
            Ok(out) if out.status.success() => {
                findings.extend(ara_sentinel::network_findings(&windows_ports(
                    &String::from_utf8_lossy(&out.stdout),
                    std::process::id(),
                )));
                checks.push("this app's listening TCP ports".into());
            }
            _ => notes.push("TCP listener check unavailable; not scored.".into()),
        }
    }
    #[cfg(not(windows))]
    notes.push("This development build does not check per-process listeners. Windows netstat path is unverified here.".into());
    let report = ara_sentinel::report(findings, std::mem::take(&mut checks));
    let mut out = format!(
        "{}\n{}\n",
        crate::i18n::fmt(
            &crate::i18n::tr("security_score"),
            &[&report.score.to_string()]
        ),
        crate::i18n::fmt(
            &crate::i18n::tr("security_checks_run"),
            &[&report.checks_run.join(", ")]
        )
    );
    out.insert_str(
        0,
        if arabic {
            "نتيجة تقديرية محدودة\n"
        } else {
            "Limited heuristic score\n"
        },
    );
    if report.findings.is_empty() {
        out.push_str(&crate::i18n::tr("security_no_findings"));
    }
    for f in report.findings {
        out.push_str(&format!(
            "\n{:?}: {}\n{}\n",
            f.severity,
            if arabic { f.title_ar } else { f.title_en },
            f.evidence
        ));
    }
    for note in notes {
        out.push_str(&format!("\n{note}\n"));
    }
    out.push_str(if arabic { "النتيجة مؤشر محدود وليست ضمان أمان. لا نفحص كل الجهاز أو جدار الحماية أو تحديثات النظام." } else { "The score is a limited heuristic, not a security guarantee. Whole-device malware, firewall and OS update checks are not included." });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn netstat_filters_pid_state_and_deduplicates_ipv6() {
        let text = "TCP 127.0.0.1:8080 0.0.0.0:0 LISTENING 42\nTCP [::]:8080 [::]:0 LISTENING 42\nTCP 0.0.0.0:99 0.0.0.0:0 LISTENING 9\nTCP 127.0.0.1:80 1.2.3.4:443 ESTABLISHED 42";
        assert_eq!(windows_ports(text, 42), vec![8080]);
    }
}
