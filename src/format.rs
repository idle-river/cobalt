//! Prompt format strings.
//!
//! Syntax: literal text with `{field}` or `{field:option}` placeholders.
//! `{{` and `}}` produce literal braces.
//!
//! Fields:
//! - `cwd`: full cwd, with $HOME shown as `~`
//! - `cwd:short`: last path component only (or `~`)
//! - `git.branch`: current git branch; empty when not in a repo
//! - `user`, `host`: user name and host name
//! - `exit_code`: last exit code
//! - `exit_code:nonzero`: last exit code, only when it is non-zero
//! - `duration`: last command's duration
//! - `duration:>N<unit>`: only when it took longer than N (units: ms, s, m)

use serde::Deserialize;
use std::{path::Path, time::Duration};

/// A prompt format string, parsed and validated when the config is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct FormatString {
    segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Literal(String),
    Field(Field),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    Cwd { short: bool },
    GitBranch,
    User,
    Host,
    ExitCode { nonzero_only: bool },
    Duration { min: Option<Duration> },
}

/// Runtime values a format string is rendered against.
#[derive(Debug, Clone, Copy)]
pub struct PromptContext<'a> {
    pub cwd: &'a Path,
    pub git_branch: Option<&'a str>,
    pub user: &'a str,
    pub host: &'a str,
    pub exit_code: i32,
    pub duration: Option<Duration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// A `{` was never closed.
    Unclosed {
        pos: usize,
    },
    /// A `}` appeared without a matching `{` (use `}}` for a literal brace).
    UnmatchedClose {
        pos: usize,
    },
    /// `{}` or `{:opt}`.
    EmptyField {
        pos: usize,
    },
    UnknownField {
        name: String,
    },
    BadOption {
        field: String,
        option: String,
    },
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormatError::Unclosed { pos } => write!(f, "unclosed '{{' at position {pos}"),
            FormatError::UnmatchedClose { pos } => {
                write!(
                    f,
                    "unmatched '}}' at position {pos} (use '}}}}' for a literal brace)"
                )
            }
            FormatError::EmptyField { pos } => write!(f, "empty field at position {pos}"),
            FormatError::UnknownField { name } => write!(f, "unknown field '{name}'"),
            FormatError::BadOption { field, option } => {
                write!(f, "invalid option '{option}' for field '{field}'")
            }
        }
    }
}

impl std::error::Error for FormatError {}

impl TryFrom<String> for FormatString {
    type Error = FormatError;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl std::str::FromStr for FormatString {
    type Err = FormatError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut segments = Vec::new();
        let mut literal = String::new();
        let mut chars = input.char_indices().peekable();

        while let Some((pos, c)) = chars.next() {
            match c {
                '{' if chars.peek().map(|&(_, c)| c) == Some('{') => {
                    chars.next();
                    literal.push('{');
                }
                '}' if chars.peek().map(|&(_, c)| c) == Some('}') => {
                    chars.next();
                    literal.push('}');
                }
                '}' => return Err(FormatError::UnmatchedClose { pos }),
                '{' => {
                    let mut token = String::new();
                    loop {
                        match chars.next() {
                            Some((_, '}')) => break,
                            Some((_, c)) => token.push(c),
                            None => return Err(FormatError::Unclosed { pos }),
                        }
                    }
                    if !literal.is_empty() {
                        segments.push(Segment::Literal(std::mem::take(&mut literal)));
                    }
                    segments.push(Segment::Field(parse_field(&token, pos)?));
                }
                c => literal.push(c),
            }
        }

        if !literal.is_empty() {
            segments.push(Segment::Literal(literal));
        }
        Ok(FormatString { segments })
    }
}

fn parse_field(token: &str, pos: usize) -> Result<Field, FormatError> {
    let (name, option) = match token.split_once(':') {
        Some((n, o)) => (n.trim(), Some(o.trim())),
        None => (token.trim(), None),
    };
    if name.is_empty() {
        return Err(FormatError::EmptyField { pos });
    }

    let bad_option = || FormatError::BadOption {
        field: name.to_string(),
        option: option.unwrap_or_default().to_string(),
    };

    match (name, option) {
        ("cwd", None) => Ok(Field::Cwd { short: false }),
        ("cwd", Some("short")) => Ok(Field::Cwd { short: true }),
        ("git.branch", None) => Ok(Field::GitBranch),
        ("user", None) => Ok(Field::User),
        ("host", None) => Ok(Field::Host),
        ("exit_code", None) => Ok(Field::ExitCode {
            nonzero_only: false,
        }),
        ("exit_code", Some("nonzero")) => Ok(Field::ExitCode { nonzero_only: true }),
        ("duration", None) => Ok(Field::Duration { min: None }),
        ("duration", Some(opt)) => {
            let threshold = opt.strip_prefix('>').ok_or_else(bad_option)?;
            let min = parse_duration(threshold.trim()).ok_or_else(bad_option)?;
            Ok(Field::Duration { min: Some(min) })
        }
        ("cwd" | "git.branch" | "user" | "host" | "exit_code", Some(_)) => Err(bad_option()),
        _ => Err(FormatError::UnknownField {
            name: name.to_string(),
        }),
    }
}

/// Parses `500ms`, `2s`, `1.5s`, `3m`.
fn parse_duration(s: &str) -> Option<Duration> {
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let (num, unit) = s.split_at(split);
    let n: f64 = num.parse().ok()?;
    let secs = match unit {
        "ms" => n / 1000.0,
        "s" => n,
        "m" => n * 60.0,
        _ => return None,
    };
    Duration::try_from_secs_f64(secs).ok()
}

fn format_duration(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.1}s", d.as_secs_f64())
    } else {
        let secs = d.as_secs();
        format!("{}m{}s", secs / 60, secs % 60)
    }
}

impl FormatString {
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    pub fn render(&self, ctx: &PromptContext) -> String {
        let mut out = String::new();
        for seg in &self.segments {
            match seg {
                Segment::Literal(s) => out.push_str(s),
                Segment::Field(field) => render_field(field, ctx, &mut out),
            }
        }
        out
    }
}

fn render_field(field: &Field, ctx: &PromptContext, out: &mut String) {
    match *field {
        Field::Cwd { short } => {
            let full = crate::simplify_home_dir(&ctx.cwd.display().to_string()).into_owned();
            if short && full != "~" && full != "/" {
                let base = ctx.cwd.file_name().map(|n| n.to_string_lossy());
                out.push_str(base.as_deref().unwrap_or(&full));
            } else {
                out.push_str(&full);
            }
        }
        Field::GitBranch => {
            if let Some(branch) = ctx.git_branch {
                out.push_str(branch);
            }
        }
        Field::User => out.push_str(ctx.user),
        Field::Host => out.push_str(ctx.host),
        Field::ExitCode { nonzero_only } => {
            if !nonzero_only || ctx.exit_code != 0 {
                out.push_str(&ctx.exit_code.to_string());
            }
        }
        Field::Duration { min } => {
            if let Some(d) = ctx.duration
                && min.is_none_or(|min| d > min)
            {
                out.push_str(&format_duration(d));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(s: &str) -> FormatString {
        s.parse().unwrap()
    }

    fn ctx<'a>(cwd: &'a Path) -> PromptContext<'a> {
        PromptContext {
            cwd,
            git_branch: Some("main"),
            user: "me",
            host: "box",
            exit_code: 0,
            duration: None,
        }
    }

    #[test]
    fn parses_literals_and_fields() {
        assert_eq!(
            fmt("{cwd:short} {git.branch} ").segments(),
            &[
                Segment::Field(Field::Cwd { short: true }),
                Segment::Literal(" ".into()),
                Segment::Field(Field::GitBranch),
                Segment::Literal(" ".into()),
            ]
        );
        assert_eq!(
            fmt("{duration:>2s}").segments(),
            &[Segment::Field(Field::Duration {
                min: Some(Duration::from_secs(2))
            })]
        );
    }

    #[test]
    fn escaped_braces() {
        assert_eq!(fmt("{{x}}").segments(), &[Segment::Literal("{x}".into())]);
    }

    #[test]
    fn parse_errors() {
        let err = |s: &str| s.parse::<FormatString>().unwrap_err();
        assert_eq!(err("abc {cwd"), FormatError::Unclosed { pos: 4 });
        assert_eq!(err("a } b"), FormatError::UnmatchedClose { pos: 2 });
        assert_eq!(err("{}"), FormatError::EmptyField { pos: 0 });
        assert!(matches!(err("{nope}"), FormatError::UnknownField { .. }));
        assert!(matches!(err("{cwd:long}"), FormatError::BadOption { .. }));
        assert!(matches!(
            err("{duration:2s}"),
            FormatError::BadOption { .. }
        ));
        assert!(matches!(
            err("{duration:>2h}"),
            FormatError::BadOption { .. }
        ));
    }

    #[test]
    fn renders_fields() {
        let cwd = Path::new("/tmp/some/project");
        let mut c = ctx(cwd);
        assert_eq!(fmt("{cwd:short} {git.branch} ").render(&c), "project main ");
        assert_eq!(fmt("{cwd}").render(&c), "/tmp/some/project");
        assert_eq!(fmt("{user}@{host}").render(&c), "me@box");

        assert_eq!(fmt("[{exit_code:nonzero}]").render(&c), "[]");
        assert_eq!(fmt("[{exit_code}]").render(&c), "[0]");
        c.exit_code = 127;
        assert_eq!(fmt("[{exit_code:nonzero}]").render(&c), "[127]");

        c.duration = Some(Duration::from_millis(1500));
        assert_eq!(fmt("{duration:>2s}").render(&c), "");
        assert_eq!(fmt("{duration:>1s}").render(&c), "1.5s");
        c.duration = Some(Duration::from_secs(125));
        assert_eq!(fmt("{duration}").render(&c), "2m5s");

        c.git_branch = None;
        assert_eq!(fmt("<{git.branch}>").render(&c), "<>");
    }
}
