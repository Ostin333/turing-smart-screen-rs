// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use anyhow::{Context, Result};

pub struct ConfigFile {
    text: String,
}

impl ConfigFile {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Cannot read configuration file {}", path.display()))?;
        Ok(Self { text: text.trim_start_matches('\u{feff}').to_owned() })
    }

    pub fn from_text(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, &self.text)
            .with_context(|| format!("Cannot write configuration file {}", path.display()))
    }

    pub fn set_str(&mut self, section: &str, key: &str, value: &str) {
        let quoted = format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""));
        self.set_raw(section, key, &quoted);
    }

    pub fn set_bare(&mut self, section: &str, key: &str, value: impl ToString) {
        self.set_raw(section, key, &value.to_string());
    }

    fn set_raw(&mut self, section: &str, key: &str, value: &str) {
        let line_ending = if self.text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = self.text.lines().map(str::to_owned).collect();
        let section_header = format!("{section}:");
        let section_start = lines.iter().position(|line| line.trim_end() == section_header);

        let Some(section_start) = section_start else {
            lines.push(section_header);
            lines.push(format!("  {key}: {value}"));
            self.text = lines.join(line_ending) + line_ending;
            return;
        };

        let section_end = lines[section_start + 1..]
            .iter()
            .position(|line| !line.is_empty() && !line.starts_with(' ') && !line.starts_with('#'))
            .map(|offset| section_start + 1 + offset)
            .unwrap_or(lines.len());

        let key_prefix = format!("{key}:");
        let existing = (section_start + 1..section_end).find(|&index| {
            let line = &lines[index];
            line.starts_with(' ') && line.trim_start().starts_with(&key_prefix)
        });

        match existing {
            Some(index) => {
                let indent: String = lines[index].chars().take_while(|c| *c == ' ').collect();
                let trailing_comment = trailing_comment(&lines[index][indent.len() + key_prefix.len()..]);
                lines[index] = format!("{indent}{key}: {value}{trailing_comment}");
            }
            None => {
                let insert_at = (section_start + 1..section_end)
                    .rev()
                    .find(|&index| !lines[index].trim().is_empty())
                    .map(|index| index + 1)
                    .unwrap_or(section_start + 1);
                lines.insert(insert_at, format!("  {key}: {value}"));
            }
        }

        let had_final_newline = self.text.ends_with('\n');
        self.text = lines.join(line_ending);
        if had_final_newline {
            self.text.push_str(line_ending);
        }
    }
}

fn trailing_comment(value_part: &str) -> String {
    let mut in_quotes: Option<char> = None;
    for (index, c) in value_part.char_indices() {
        match (in_quotes, c) {
            (None, '"' | '\'') => in_quotes = Some(c),
            (Some(q), _) if q == c => in_quotes = None,
            (None, '#') if index > 0 && value_part[..index].ends_with(' ') => {
                return format!(" {}", value_part[index..].trim_end());
            }
            _ => {}
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "---\nconfig:\n  # Theme to use\n  THEME: Old\n  PING: 8.8.8.8 # address\n\ndisplay:\n  # Display revision\n  REVISION: A\n  BRIGHTNESS: 20\n";

    #[test]
    fn replaces_values_and_keeps_comments() {
        let mut file = ConfigFile::from_text(SAMPLE);
        file.set_str("config", "THEME", "New");
        file.set_str("config", "PING", "1.1.1.1");
        file.set_bare("display", "BRIGHTNESS", 70);
        file.set_bare("display", "DISPLAY_REVERSE", false);
        let text = file.text();
        assert!(text.contains("  # Theme to use\n  THEME: \"New\"\n"));
        assert!(text.contains("  PING: \"1.1.1.1\" # address\n"));
        assert!(text.contains("  BRIGHTNESS: 70\n  DISPLAY_REVERSE: false\n"));
        let parsed: serde_yaml_ng::Value = serde_yaml_ng::from_str(text).unwrap();
        assert_eq!(parsed["config"]["THEME"].as_str(), Some("New"));
        assert_eq!(parsed["display"]["REVISION"].as_str(), Some("A"));
    }
}
