use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::support::{Error, Result};

const SCHEMA_VERSION: u64 = 1;

/// A Hex meeting folder. Afterword only ever reads from it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Meeting {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created_at_ms: i64,
    pub ended_at_ms: Option<i64>,
    pub duration_ms: Option<i64>,
    pub app: Option<String>,
    pub notes: Option<Notes>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    #[serde(skip)]
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Notes {
    pub title: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Chapter {
    pub title: String,
    pub summary: Option<String>,
    pub start_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Speaker {
    #[serde(rename(deserialize = "microphone"))]
    You,
    #[serde(rename(deserialize = "system"))]
    Them,
}

/// One transcript line that matched a search.
#[derive(Debug, Clone, Serialize)]
pub struct TranscriptHit {
    pub meeting_id: String,
    pub start_ms: i64,
    pub speaker: Speaker,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Segment {
    pub source: Speaker,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Transcript {
    pub segments: Vec<Segment>,
    pub sha256: String,
}

impl Meeting {
    /// Every meeting, newest first. One unreadable manifest fails the whole listing on purpose.
    pub fn all(hex_dir: &Path) -> Result<Vec<Meeting>> {
        let entries = fs::read_dir(hex_dir).map_err(Error::io(hex_dir))?;

        let mut meetings = Vec::new();
        for entry in entries {
            let dir = entry.map_err(Error::io(hex_dir))?.path();
            if dir.join("manifest.json").is_file() {
                meetings.push(Self::load(&dir)?);
            }
        }

        meetings.sort_by(|a, b| b.created_at_ms.cmp(&a.created_at_ms).then_with(|| a.id.cmp(&b.id)));
        Ok(meetings)
    }

    /// Case-insensitive substring search over every transcript, newest meetings first.
    pub fn search(hex_dir: &Path, query: &str, limit: usize) -> Result<Vec<TranscriptHit>> {
        // A few lines per meeting keeps one long call from crowding out the rest.
        const PER_MEETING: usize = 3;
        let needle = query.trim().to_lowercase();
        if needle.chars().count() < 2 {
            return Ok(Vec::new());
        }

        let mut hits = Vec::new();
        for meeting in Self::all(hex_dir)? {
            let matching = meeting
                .transcript()?
                .segments
                .into_iter()
                .filter(|s| s.text.to_lowercase().contains(&needle));
            hits.extend(matching.take(PER_MEETING).map(|s| TranscriptHit {
                meeting_id: meeting.id.clone(),
                start_ms: s.start_ms,
                speaker: s.source,
                text: s.text,
            }));
            if hits.len() >= limit {
                hits.truncate(limit);
                break;
            }
        }
        Ok(hits)
    }

    pub fn find(hex_dir: &Path, id: &str) -> Result<Meeting> {
        let is_safe = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !is_safe {
            return Err(Error::InvalidMeetingId(id.into()));
        }

        let dir = hex_dir.join(id);
        if !dir.join("manifest.json").is_file() {
            return Err(Error::MeetingNotFound(id.into()));
        }
        Self::load(&dir)
    }

    /// Hex's title without the recording window's suffix (" – Microphone recording - Helium – Acme").
    pub fn short_title(&self) -> &str {
        match self.title.split_once(" – ") {
            Some((name, window)) if window.contains("recording") => name.trim(),
            _ => self.title.trim(),
        }
    }

    /// An unnamed Google Meet call is titled by its code (`dxy-yqdy-vdz`), which says nothing about it.
    pub fn has_meaningful_title(&self) -> bool {
        let title = self.short_title();
        let is_meet_code =
            title.split('-').map(str::len).eq([3, 4, 3]) && title.chars().all(|c| c == '-' || c.is_ascii_lowercase());
        !title.is_empty() && !is_meet_code
    }

    /// Hex's own title whenever it means something; the generated one only replaces a meaningless title.
    pub fn display_title<'a>(&'a self, generated: Option<&'a str>) -> &'a str {
        match generated {
            Some(generated) if !self.has_meaningful_title() => generated,
            _ => self.short_title(),
        }
    }

    pub fn is_complete(&self) -> bool {
        self.status == "complete" && self.ended_at_ms.is_some()
    }

    pub fn transcript(&self) -> Result<Transcript> {
        let path = self.dir.join("transcript.ndjson");
        let bytes = fs::read(&path).map_err(Error::io(&path))?;

        let mut segments = Vec::new();
        for line in bytes
            .split(|b| *b == b'\n')
            .filter(|l| !l.iter().all(u8::is_ascii_whitespace))
        {
            let segment = serde_json::from_slice(line).map_err(|source| Error::Parse {
                path: path.clone(),
                source,
            })?;
            segments.push(segment);
        }

        let sha256 = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        Ok(Transcript { segments, sha256 })
    }

    fn load(dir: &Path) -> Result<Meeting> {
        let path = dir.join("manifest.json");
        let bytes = fs::read(&path).map_err(Error::io(&path))?;
        let parse_error = |source| Error::Parse {
            path: path.clone(),
            source,
        };

        let raw: Value = serde_json::from_slice(&bytes).map_err(parse_error)?;
        let version = raw.get("schema_version").and_then(Value::as_u64);
        if version != Some(SCHEMA_VERSION) {
            return Err(Error::UnsupportedSchema { path, version });
        }

        let mut meeting: Meeting = serde_json::from_value(raw).map_err(parse_error)?;
        meeting.dir = dir.to_path_buf();
        Ok(meeting)
    }
}

impl Transcript {
    /// One line per segment, tagged with start_ms so the model can cite it back.
    pub fn to_prompt_text(&self) -> String {
        self.segments
            .iter()
            .map(|s| format!("[{} @{}] {}: {}\n", clock(s.start_ms), s.start_ms, s.source, s.text))
            .collect()
    }

    /// The start_ms of the segment nearest to `ms`, so a model can't cite a moment that doesn't exist.
    pub fn snap(&self, ms: i64) -> Option<i64> {
        self.segments
            .iter()
            .map(|s| s.start_ms)
            .min_by_key(|start| start.abs_diff(ms))
    }
}

impl fmt::Display for Speaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Speaker::You => "You",
            Speaker::Them => "Them",
        })
    }
}

pub fn clock(ms: i64) -> String {
    let secs = ms / 1000;
    match secs / 3600 {
        0 => format!("{:02}:{:02}", secs / 60, secs % 60),
        hours => format!("{hours}:{:02}:{:02}", secs / 60 % 60, secs % 60),
    }
}
