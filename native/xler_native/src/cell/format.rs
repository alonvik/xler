// Expose only properties returned by Calamine's public Style API.
use calamine::Style;
use rustler::{Encoder, Env, NifMap, Term};

// Keep the exact floating-point representation in the format cache key.
#[derive(Debug, PartialEq, Eq, Hash)]
struct FontSize(u64);

impl Encoder for FontSize {
    fn encode<'a>(&self, env: Env<'a>) -> Term<'a> {
        f64::from_bits(self.0).encode(env)
    }
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
pub(crate) struct Format {
    number_format: Option<String>,
    format_id: Option<u32>,
    font: Option<Font>,
    fill: Option<Fill>,
    alignment: Option<Alignment>,
    borders: Option<Borders>,
    protection: Option<Protection>,
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Font {
    name: Option<String>,
    size: Option<FontSize>,
    bold: bool,
    italic: bool,
    underline: String,
    strikethrough: bool,
    color: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Fill {
    pattern: String,
    foreground: Option<String>,
    background: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Alignment {
    horizontal: String,
    vertical: String,
    rotation: String,
    wrap_text: bool,
    indent: Option<u8>,
    shrink_to_fit: bool,
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Borders {
    left: Border,
    right: Border,
    top: Border,
    bottom: Border,
    diagonal_up: Border,
    diagonal_down: Border,
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Border {
    style: String,
    color: Option<String>,
}

impl From<&calamine::Border> for Border {
    fn from(border: &calamine::Border) -> Self {
        Self {
            style: format!("{:?}", border.style),
            color: border.color.map(|c| c.to_string()),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, NifMap)]
#[rustler(encode)]
struct Protection {
    locked: bool,
    hidden: bool,
}

impl From<&Style> for Format {
    fn from(style: &Style) -> Self {
        Self {
            number_format: style.number_format.as_ref().map(|n| n.format_code.clone()),
            format_id: style.number_format.as_ref().and_then(|n| n.format_id),
            font: style.font.as_ref().map(|f| Font {
                name: f.name.clone(),
                size: f.size.map(|size| FontSize(size.to_bits())),
                bold: f.is_bold(),
                italic: f.is_italic(),
                underline: format!("{:?}", f.underline),
                strikethrough: f.strikethrough,
                color: f.color.map(|c| c.to_string()),
            }),
            fill: style.fill.as_ref().map(|f| Fill {
                pattern: format!("{:?}", f.pattern),
                foreground: f.foreground_color.map(|c| c.to_string()),
                background: f.background_color.map(|c| c.to_string()),
            }),
            alignment: style.alignment.as_ref().map(|a| Alignment {
                horizontal: format!("{:?}", a.horizontal),
                vertical: format!("{:?}", a.vertical),
                rotation: format!("{:?}", a.text_rotation),
                wrap_text: a.wrap_text,
                indent: a.indent,
                shrink_to_fit: a.shrink_to_fit,
            }),
            borders: style.borders.as_ref().map(|b| Borders {
                left: (&b.left).into(),
                right: (&b.right).into(),
                top: (&b.top).into(),
                bottom: (&b.bottom).into(),
                diagonal_up: (&b.diagonal_up).into(),
                diagonal_down: (&b.diagonal_down).into(),
            }),
            protection: style.protection.as_ref().map(|p| Protection {
                locked: p.locked,
                hidden: p.hidden,
            }),
        }
    }
}
