use anyhow::Context;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::{fs, path};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SectionKind {
    Lecture,
    Lab,
    Recitation,
    Seminar,
}

impl SectionKind {
    fn from_token(s: &str) -> Option<Self> {
        match s {
            "L" | "l" => Some(Self::Lecture),
            "Lb" | "lb" => Some(Self::Lab),
            "R" | "r" => Some(Self::Recitation),
            "S" | "s" => Some(Self::Seminar),
            _ => None,
        }
    }

    pub fn name_fragment(self) -> &'static str {
        match self {
            Self::Lecture => "Lecture",
            Self::Lab => "Lab",
            Self::Recitation => "Recitation",
            Self::Seminar => "Seminar",
        }
    }
}

#[derive(Debug, Error)]
pub enum ScheduleError {
    #[error("line {line}: unknown section kind {token:?} - expected L, Lb, R, or S")]
    UnknownKind { line: usize, token: String },

    #[error("line {line}: {kind:?} section listed twice - pick one")]
    DuplicateKind { line: usize, kind: SectionKind },

    #[error(
        "line {line}: cannot read {text:?} as a section - expected a number \
        followed by a kind, like 3L or 8Lb"
    )]
    MalformedSection { line: usize, text: String },

    #[error("line {line}: nothing after `:` - expected sections like `3L, 8Lb`")]
    NoSections { line: usize },

    #[error("line {line}: missing course code before `:` - expected something like `GAZ 101`")]
    MissingCode { line: usize },
}

static SECTION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+)\s*([A-Za-z]+)$").unwrap());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Course {
    pub code: String,
    pub sections: BTreeMap<SectionKind, String>,
}

impl Course {
    pub fn section_value(&self, kind: SectionKind) -> Option<String> {
        self.sections.get(&kind).map(|n| format!("Section {n}"))
    }

    pub fn code_upper(&self) -> String {
        self.code.to_uppercase()
    }
}

fn parse_line(line: &str, line_no: usize) -> Result<Option<Course>, ScheduleError> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }

    let Some((code, rest)) = line.split_once(':') else {
        return Ok(None);
    };

    let code = code.trim();
    let rest = rest.trim();
    if code.is_empty() {
        return Err(ScheduleError::MissingCode { line: line_no });
    }

    let mut sections = BTreeMap::new();
    for piece in rest.split(',') {
        let piece = piece.trim();
        if piece.is_empty() {
            continue;
        }

        let caps = SECTION_RE
            .captures(piece)
            .ok_or_else(|| ScheduleError::MalformedSection {
                line: line_no,
                text: piece.to_string(),
            })?;

        let digits = &caps[1];
        let token = &caps[2];

        let kind = SectionKind::from_token(token).ok_or_else(|| ScheduleError::UnknownKind {
            line: line_no,
            token: token.to_string(),
        })?;

        if sections.insert(kind, digits.to_string()).is_some() {
            return Err(ScheduleError::DuplicateKind {
                line: line_no,
                kind,
            });
        }
    }

    if sections.is_empty() {
        return Err(ScheduleError::NoSections { line: line_no });
    }

    Ok(Some(Course {
        code: code.to_string(),
        sections,
    }))
}

fn parse_schedule(input: &str) -> Result<Vec<Course>, ScheduleError> {
    let mut courses = Vec::new();
    for (i, ln) in input.lines().enumerate() {
        if let Some(course) = parse_line(ln, i + 1)? {
            courses.push(course);
        }
    }

    Ok(courses)
}

pub fn load(path: &path::Path) -> anyhow::Result<Vec<Course>> {
    let txt = fs::read_to_string(path)
        .with_context(|| format!("reading schedule from {}", path.display()))?;
    parse_schedule(&txt).with_context(|| format!("parsing schedule from {}", path.display()))
}
