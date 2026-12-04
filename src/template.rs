use chrono::{DateTime, Datelike, Local, Timelike};

pub struct Template {
    pattern: String,
}

impl Template {
    /// Resolve a custom template string or a preset code ("00"–"17").
    pub fn resolve(preset: Option<&str>, custom: Option<&str>, debug: bool) -> Self {
        if let Some(custom_style) = custom {
            if debug {
                println!("DEBUG template: using custom pattern '{custom_style}'");
            }
            return Self {
                pattern: custom_style.to_string(),
            };
        }

        let code = preset.unwrap_or("00");
        let pattern = match preset_pattern(code) {
            Some(p) => {
                if debug {
                    println!("DEBUG template: preset '{code}' -> '{p}'");
                }
                p.to_string()
            }
            None => {
                eprintln!("Unknown preset '{code}', defaulting to 00");
                String::from("YYYY-MM-DD_filename.ext")
            }
        };

        Self { pattern }
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Replace YYYY, MM, DD, HH, NN, SS, FILENAME, and EXT using the current local time.
    pub fn apply_tokens(&self, stem: &str, extension: &str) -> String {
        self.apply_tokens_at(Local::now(), stem, extension)
    }

    fn apply_tokens_at(&self, now: DateTime<Local>, stem: &str, extension: &str) -> String {
        let year = format!("{:04}", now.year());
        let month = format!("{:02}", now.month());
        let day = format!("{:02}", now.day());
        let hour = format!("{:02}", now.hour());
        let minute = format!("{:02}", now.minute());
        let second = format!("{:02}", now.second());

        let mut result = self
            .pattern
            .replace("YYYY", &year)
            .replace("MM", &month)
            .replace("DD", &day)
            .replace("HH", &hour)
            .replace("NN", &minute)
            .replace("SS", &second)
            .replace("FILENAME", stem);

        if extension.is_empty() {
            result = result.replace(".EXT", "").replace("EXT", "");
        } else {
            result = result.replace("EXT", extension);
        }

        result
    }
}

fn preset_pattern(code: &str) -> Option<&'static str> {
    match code.trim() {
        "0" | "00" => Some("YYYY-MM-DD_FILENAME.EXT"),
        "1" | "01" => Some("YYYY-MM-DD-FILENAME.EXT"),
        "2" | "02" => Some("YYYY_MM_DD_FILENAME.EXT"),
        "3" | "03" => Some("YYYYMMDD-FILENAME.EXT"),
        "4" | "04" => Some("YYYYMMDD_FILENAME.EXT"),
        "5" | "05" => Some("MM-DD-YYYY-FILENAME.EXT"),
        "6" | "06" => Some("MM_DD_YYYY_FILENAME.EXT"),
        "7" | "07" => Some("MMDDYYYY-FILENAME.EXT"),
        "8" | "08" => Some("MMDDYYYY_FILENAME.EXT"),
        "9" | "09" => Some("FILENAME-YYYY-MM-DD.EXT"),
        "10" => Some("FILENAME_YYYY_MM_DD.EXT"),
        "11" => Some("FILENAMEYYYYMMDD.EXT"),
        "12" => Some("FILENAMEYYYYMMDD.EXT"),
        "13" => Some("FILENAME-MM-DD-YYYY.EXT"),
        "14" => Some("FILENAME_MM_DD_YYYY.EXT"),
        "15" => Some("FILENAME-MMDDYYYY.EXT"),
        "16" => Some("FILENAME_MMDDYYYY.EXT"),
        "17" => Some("YYYY-MM-DD_HH-NN-SS_FILENAME.EXT"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn sample_time() -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 2, 18, 20, 5)
            .single()
            .expect("valid test timestamp")
    }

    #[test]
    fn all_presets_00_to_17_match_expected_format() {
        let now = sample_time();
        let expected_cases = [
            ("00", "2026-12-02_report.pdf"),
            ("01", "2026-12-02-report.pdf"),
            ("02", "2026_12_02_report.pdf"),
            ("03", "20261202-report.pdf"),
            ("04", "20261202_report.pdf"),
            ("05", "12-02-2026-report.pdf"),
            ("06", "12_02_2026_report.pdf"),
            ("07", "12022026-report.pdf"),
            ("08", "12022026_report.pdf"),
            ("09", "report-2026-12-02.pdf"),
            ("10", "report_2026_12_02.pdf"),
            ("11", "report20261202.pdf"),
            ("12", "report20261202.pdf"),
            ("13", "report-12-02-2026.pdf"),
            ("14", "report_12_02_2026.pdf"),
            ("15", "report-12022026.pdf"),
            ("16", "report_12022026.pdf"),
            ("17", "2026-12-02_18-20-05_report.pdf"),
        ];

        for (code, expected) in expected_cases {
            let tmpl = Template::resolve(Some(code), None, false);
            let actual = tmpl.apply_tokens_at(now, "report", "pdf");
            assert_eq!(actual, expected, "mismatch for preset {code}");
        }
    }

    #[test]
    fn custom_patterns_handle_literals_time_tokens_and_case_sensitivity() {
        let now = sample_time();

        let cases = [
            // Static prefix/suffix around a token
            ("abcYYYYdef", "report", "pdf", "abc2026def"),
            // Date + time tokens (note NN for minute)
            (
                "FirewallLog3312_YYYY-MM-DD_HH:NN:SS.EXT",
                "fw",
                "log",
                "FirewallLog3312_2026-12-02_18:20:05.log",
            ),
            // No filename or extension tokens in custom pattern
            ("backup_YYYYMMDD", "ignored", "zip", "backup_20261202"),
            // Missing extension strips ".ext" cleanly
            ("YYYY-MM-DD_FILENAME.EXT", "README", "", "2026-12-02_README"),
            // Case sensitivity: lowercase yyyy/mm/dd stay untouched
            (
                "yyyy-mm-dd_YYYY-MM-DD",
                "notes",
                "txt",
                "yyyy-mm-dd_2026-12-02",
            ),
        ];

        for (pattern, stem, ext, expected) in cases {
            let tmpl = Template::resolve(None, Some(pattern), false);
            let actual = tmpl.apply_tokens_at(now, stem, ext);
            assert_eq!(actual, expected, "mismatch for custom pattern '{pattern}'");
        }
    }
}
