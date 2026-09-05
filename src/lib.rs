use sha2::Digest;
use sha2::Sha256;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::io;
use std::io::ErrorKind;
use std::io::Read;

#[derive(Debug, Clone)]
pub struct ReportOptions {
    pub filter: bool,
    pub count_min: u64,
    pub count_max: u64,
    pub count_equal: Option<u64>,
    pub digest_equal: Option<String>,
    pub sorted: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self {
            filter: false,
            count_min: 2,
            count_max: u64::MAX,
            count_equal: None,
            digest_equal: None,
            sorted: false,
        }
    }
}

pub fn hash_reader<R: Read>(reader: &mut R) -> io::Result<String> {
    let mut hasher = Sha256::new();
    io::copy(reader, &mut hasher)?;
    let digest = hasher.finalize();
    Ok(format!("{:x}", digest))
}

pub fn build_report(lines: &[String], options: &ReportOptions) -> Vec<String> {
    let parsed: Vec<(&str, &str)> = lines
        .iter()
        .filter_map(|line| line.split_once(' '))
        .collect();

    let mut counts: HashMap<&str, u64> = HashMap::new();
    for (digest, _) in &parsed {
        *counts.entry(*digest).or_insert(0) += 1;
    }

    if options.sorted {
        let mut visible: Vec<(u64, String, String)> = parsed
            .iter()
            .filter_map(|(digest, file_path)| {
                let count = counts.get(*digest).copied().unwrap_or(0);
                if should_show_entry(digest, count, options) {
                    Some((count, (*digest).to_string(), (*file_path).to_string()))
                } else {
                    None
                }
            })
            .collect();

        visible.sort_by(|a, b| match b.0.cmp(&a.0) {
            Ordering::Equal => a.cmp(b),
            other => other,
        });

        visible
            .into_iter()
            .map(|(count, digest, file_path)| format!("{} {} {}", count, digest, file_path))
            .collect()
    } else {
        parsed
            .into_iter()
            .filter_map(|(digest, file_path)| {
                let count = counts.get(digest).copied().unwrap_or(0);
                if !should_show_entry(digest, count, options) {
                    return None;
                }

                if options.filter {
                    Some(format!("{} {}", digest, file_path))
                } else {
                    Some(format!("{} {} {}", count, digest, file_path))
                }
            })
            .collect()
    }
}

pub fn decode_lines(bytes: &[u8]) -> io::Result<Vec<String>> {
    let text = decode_text(bytes)?;
    Ok(text.lines().map(str::to_string).collect())
}

fn decode_text(bytes: &[u8]) -> io::Result<String> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8(bytes[3..].to_vec())
            .map_err(|err| io::Error::new(ErrorKind::InvalidData, err));
    }

    if bytes.starts_with(&[0xFF, 0xFE]) {
        return decode_utf16(&bytes[2..], true);
    }

    if bytes.starts_with(&[0xFE, 0xFF]) {
        return decode_utf16(&bytes[2..], false);
    }

    if let Ok(text) = String::from_utf8(bytes.to_vec()) {
        return Ok(text);
    }

    if looks_like_utf16_le(bytes) {
        return decode_utf16(bytes, true);
    }

    if looks_like_utf16_be(bytes) {
        return decode_utf16(bytes, false);
    }

    Err(io::Error::new(
        ErrorKind::InvalidData,
        "input is not valid UTF-8 or UTF-16",
    ))
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> io::Result<String> {
    if bytes.len() % 2 != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "UTF-16 input has odd byte length",
        ));
    }

    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| {
            if little_endian {
                u16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                u16::from_be_bytes([chunk[0], chunk[1]])
            }
        })
        .collect();

    String::from_utf16(&units).map_err(|err| io::Error::new(ErrorKind::InvalidData, err))
}

fn looks_like_utf16_le(bytes: &[u8]) -> bool {
    if bytes.len() < 4 || bytes.len() % 2 != 0 {
        return false;
    }

    let odd_zeros = bytes.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
    odd_zeros * 2 >= bytes.len() / 2
}

fn looks_like_utf16_be(bytes: &[u8]) -> bool {
    if bytes.len() < 4 || bytes.len() % 2 != 0 {
        return false;
    }

    let even_zeros = bytes.iter().step_by(2).filter(|&&b| b == 0).count();
    even_zeros * 2 >= bytes.len() / 2
}

fn should_show_entry(digest: &str, count: u64, options: &ReportOptions) -> bool {
    if let Some(expected_count) = options.count_equal {
        return count == expected_count;
    }

    if let Some(expected_digest) = options.digest_equal.as_deref() {
        return digest == expected_digest;
    }

    (count >= options.count_min) && (count <= options.count_max)
}

#[cfg(test)]
mod tests {
    use super::{build_report, decode_lines, hash_reader, ReportOptions};

    fn sample_lines() -> Vec<String> {
        vec![
            "a /tmp/f1".to_string(),
            "b /tmp/f2".to_string(),
            "a /tmp/f3".to_string(),
            "c /tmp/f4".to_string(),
            "malformed_line".to_string(),
        ]
    }

    #[test]
    fn default_mode_keeps_only_duplicates() {
        let options = ReportOptions::default();
        let report = build_report(&sample_lines(), &options);
        assert_eq!(report, vec!["2 a /tmp/f1", "2 a /tmp/f3"]);
    }

    #[test]
    fn filter_mode_prints_digest_and_path_only() {
        let options = ReportOptions {
            filter: true,
            ..ReportOptions::default()
        };
        let report = build_report(&sample_lines(), &options);
        assert_eq!(report, vec!["a /tmp/f1", "a /tmp/f3"]);
    }

    #[test]
    fn count_equal_takes_priority_over_range() {
        let options = ReportOptions {
            count_equal: Some(1),
            ..ReportOptions::default()
        };
        let report = build_report(&sample_lines(), &options);
        assert_eq!(report, vec!["1 b /tmp/f2", "1 c /tmp/f4"]);
    }

    #[test]
    fn digest_equal_takes_priority_over_range() {
        let options = ReportOptions {
            digest_equal: Some("c".to_string()),
            ..ReportOptions::default()
        };
        let report = build_report(&sample_lines(), &options);
        assert_eq!(report, vec!["1 c /tmp/f4"]);
    }

    #[test]
    fn sorted_mode_orders_by_count_then_value() {
        let options = ReportOptions {
            sorted: true,
            count_min: 1,
            ..ReportOptions::default()
        };
        let report = build_report(&sample_lines(), &options);
        assert_eq!(
            report,
            vec!["2 a /tmp/f1", "2 a /tmp/f3", "1 b /tmp/f2", "1 c /tmp/f4"]
        );
    }

    #[test]
    fn hash_reader_is_stable() {
        let mut data = "hello world".as_bytes();
        let digest = hash_reader(&mut data).expect("digest should be computed");
        assert_eq!(
            digest,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
    }

    #[test]
    fn decode_lines_supports_utf8() {
        let input = b"a /tmp/f1\nb /tmp/f2\n";
        let lines = decode_lines(input).expect("utf8 decode should work");
        assert_eq!(lines, vec!["a /tmp/f1", "b /tmp/f2"]);
    }

    #[test]
    fn decode_lines_supports_utf16_le_with_bom() {
        let mut input = vec![0xFF, 0xFE];
        for unit in "a /tmp/f1\nb /tmp/f2\n".encode_utf16() {
            input.extend_from_slice(&unit.to_le_bytes());
        }

        let lines = decode_lines(&input).expect("utf16 le decode should work");
        assert_eq!(lines, vec!["a /tmp/f1", "b /tmp/f2"]);
    }

    #[test]
    fn decode_lines_supports_utf16_be_with_bom() {
        let mut input = vec![0xFE, 0xFF];
        for unit in "a /tmp/f1\nb /tmp/f2\n".encode_utf16() {
            input.extend_from_slice(&unit.to_be_bytes());
        }

        let lines = decode_lines(&input).expect("utf16 be decode should work");
        assert_eq!(lines, vec!["a /tmp/f1", "b /tmp/f2"]);
    }
}

