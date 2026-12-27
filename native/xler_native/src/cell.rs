use calamine::{Data, ExcelDateTime, ExcelDateTimeType, Style};
use ironcalc_base::formatter::lexer::{Lexer, Token};
use rustler::{NifStruct, NifUnitEnum, NifUntaggedEnum};

mod format;
use format::Format;

#[derive(Clone, Copy, Debug, PartialEq, NifUnitEnum)]
#[rustler(encode)]
pub enum Kind {
    Integer,
    Float,
    String,
    Boolean,
    Date,
    Time,
    Datetime,
    Duration,
    Error,
    Empty,
    Formula,
}

#[derive(Clone, Debug, NifUntaggedEnum)]
#[rustler(encode)]
pub enum Value {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Text(String),
}

#[derive(Debug, NifStruct)]
#[module = "Xler"]
#[rustler(encode)]
pub struct Cell {
    pub value: Option<Value>,
    pub r#type: Kind,
    format: Option<Box<Format>>,
}

impl Cell {
    fn new(kind: Kind, value: Option<Value>) -> Self {
        Self {
            value,
            r#type: kind,
            format: None,
        }
    }

    pub fn empty() -> Self {
        Self::new(Kind::Empty, None)
    }

    pub fn text(kind: Kind, value: String) -> Self {
        Self::new(kind, Some(Value::Text(value)))
    }

    pub fn boolean(value: bool) -> Self {
        Self::new(Kind::Boolean, Some(Value::Boolean(value)))
    }

    fn number(n: f64) -> Self {
        // XLSX and formula results use doubles even for whole numbers.
        if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 {
            Self::new(Kind::Integer, Some(Value::Integer(n as i64)))
        } else {
            Self::new(Kind::Float, Some(Value::Float(n)))
        }
    }

    pub fn from_data(value: &Data, style: Option<&Style>) -> Self {
        match value {
            Data::Int(n) => Self::new(Kind::Integer, Some(Value::Integer(*n))),
            Data::Float(n) => Self::number(*n),
            Data::String(s) => Self::text(Kind::String, s.clone()),
            Data::Bool(b) => Self::boolean(*b),
            Data::Error(e) => Self::text(Kind::Error, e.to_string()),
            Data::Empty => Self::empty(),
            Data::DateTime(dt) => iso(*dt, temporal_kind(style)),
            Data::DurationIso(s) => Self::text(Kind::Duration, s.clone()),
            Data::DateTimeIso(s) => {
                let kind = if s.contains('T') {
                    Kind::Datetime
                } else if s.contains(':') {
                    Kind::Time
                } else {
                    Kind::Date
                };
                Self::text(kind, s.clone())
            }
        }
    }

    pub fn calculated(n: f64, style: Option<&Style>, cached: Option<&Data>, is_1904: bool) -> Self {
        let kind = match (temporal_kind(style), cached) {
            (Some(k), _) => Some(k),
            (None, Some(Data::DurationIso(_))) => Some(Kind::Duration),
            (None, Some(Data::DateTime(dt))) if dt.is_duration() => Some(Kind::Duration),
            (None, Some(Data::DateTime(_) | Data::DateTimeIso(_))) => None,
            _ => return Self::number(n),
        };
        iso(
            ExcelDateTime::new(n, ExcelDateTimeType::DateTime, is_1904),
            kind,
        )
    }

    pub fn with_style(mut self, style: Option<&Style>) -> Self {
        self.format = style
            .filter(|s| !s.is_empty())
            .map(|s| Box::new(Format::from(s)));
        self
    }

    pub fn into_string(self) -> String {
        match self.value {
            None => String::new(),
            Some(Value::Integer(n)) => n.to_string(),
            Some(Value::Float(n)) => n.to_string(),
            Some(Value::Boolean(b)) => b.to_string(),
            Some(Value::Text(s)) => s,
        }
    }
}

// Excel uses the same serial for dates and midnight datetimes. The number
// format also distinguishes clock times from elapsed hours.
fn temporal_kind(style: Option<&Style>) -> Option<Kind> {
    let code = &style?.number_format.as_ref()?.format_code;
    use Token::*;
    let mut lexer = Lexer::new(code);
    let (mut date, mut month, mut time) = (false, false, false);
    loop {
        match lexer.next_token() {
            EOF | ILLEGAL | Separator => break,
            ElapsedHour | ElapsedMinute | ElapsedSecond | ElapsedHourPadded
            | ElapsedMinutePadded | ElapsedSecondPadded => return Some(Kind::Duration),
            Hour | HourPadded | Second | SecondPadded | AMPM => time = true,
            // m and mm can mean minutes in a clock format.
            Month | MonthPadded => month = true,
            token if token.is_date() => date = true,
            _ => {}
        }
    }
    match (date, time) {
        (true, true) => Some(Kind::Datetime),
        (false, true) => Some(Kind::Time),
        _ if date || month => Some(Kind::Date),
        _ => None,
    }
}

fn iso(dt: ExcelDateTime, format: Option<Kind>) -> Cell {
    if dt.is_duration() || matches!(format, Some(Kind::Duration)) {
        return Cell::text(Kind::Duration, duration(dt.as_f64()));
    }
    let (y, m, d, h, min, s, ms) = dt.to_ymd_hms_milli();
    let date = || format!("{y:04}-{m:02}-{d:02}");
    let time = || format!("{h:02}:{min:02}:{s:02}{}", fraction(ms));
    // Older Excel formats expose the serial without a detailed style.
    let fallback = if dt.as_f64() < 1.0 {
        Kind::Time
    } else if (h, min, s, ms) == (0, 0, 0, 0) {
        Kind::Date
    } else {
        Kind::Datetime
    };
    let kind = format.unwrap_or(fallback);
    let value = match kind {
        Kind::Date => date(),
        Kind::Time => time(),
        _ => format!("{}T{}", date(), time()),
    };
    Cell::text(kind, value)
}

fn fraction(ms: u16) -> String {
    if ms == 0 {
        String::new()
    } else {
        format!(".{ms:03}")
    }
}

fn duration(days: f64) -> String {
    let ms = (days.abs() * 86_400_000.0).round() as u64;
    let (hours, minutes, seconds) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60);
    let mut out = String::from(if days < 0.0 { "-PT" } else { "PT" });
    if hours > 0 {
        out.push_str(&format!("{hours}H"));
    }
    if minutes > 0 {
        out.push_str(&format!("{minutes}M"));
    }
    if ms == 0 || !ms.is_multiple_of(60_000) {
        out.push_str(&format!("{seconds}{}S", fraction((ms % 1000) as u16)));
    }
    out
}
