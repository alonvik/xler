mod ods;

use crate::cell::{Cell, Format, Kind};
use calamine::{CellType, Data, Range, Reader, Sheets};
use ironcalc_base::{cell::CellValue, Model};
use std::{collections::HashMap, fs::File, io::BufReader};

#[derive(rustler::NifUnitEnum, PartialEq)]
pub enum FormulaMode {
    Calculate,
    Formula,
    Cached,
}

type Workbook = Sheets<BufReader<File>>;

// Calamine iterates relative to each range's own top-left corner.
fn cells<T: CellType>(range: &Range<T>) -> impl Iterator<Item = ((u32, u32), &T)> {
    let (row, col) = range.start().unwrap_or_default();
    range
        .used_cells()
        .map(move |(r, c, value)| ((row + r as u32, col + c as u32), value))
}

fn excel_formula(text: &str) -> String {
    if text.starts_with('=') {
        text.to_owned()
    } else {
        format!("={text}")
    }
}

fn load_sheet(
    model: &mut Model,
    sheet: u32,
    values: &Range<Data>,
    formulas: &Range<String>,
    translate: fn(&str) -> String,
) -> Result<(), String> {
    for ((r, c), value) in cells(values) {
        if formulas.get_value((r, c)).is_some_and(|f| !f.is_empty()) {
            continue;
        }
        let (row, col) = (r as i32 + 1, c as i32 + 1);
        match value {
            Data::Int(n) => model.update_cell_with_number(sheet, row, col, *n as f64),
            Data::Float(n) => model.update_cell_with_number(sheet, row, col, *n),
            Data::DateTime(dt) => model.update_cell_with_number(sheet, row, col, dt.as_f64()),
            Data::Bool(b) => model.update_cell_with_bool(sheet, row, col, *b),
            Data::Error(e) => model.set_user_input(sheet, row, col, e.to_string()),
            Data::String(s) | Data::DateTimeIso(s) | Data::DurationIso(s) => {
                model.update_cell_with_text(sheet, row, col, s)
            }
            Data::Empty => continue,
        }?;
    }
    for ((r, c), text) in cells(formulas) {
        model.update_cell_with_formula(sheet, r as i32 + 1, c as i32 + 1, translate(text))?;
    }
    Ok(())
}

fn calculate(
    mut book: Workbook,
    worksheet: &str,
    values: &Range<Data>,
    formulas: &Range<String>,
) -> Result<(Model<'static>, u32), String> {
    let translate: fn(&str) -> String = match book {
        Sheets::Ods(_) => ods::translate,
        _ => excel_formula,
    };
    let names = book.sheet_names();
    let mut model = Model::new_empty("xler", "en", "UTC", "en")?;
    // Register all names before parsing any forward sheet references.
    model.rename_sheet_by_index(0, &names[0])?;
    for name in names.iter().skip(1) {
        model.add_sheet(name)?;
    }
    let mut target = None;
    for (i, name) in names.iter().enumerate() {
        let index = i as u32;
        if name == worksheet {
            target = Some(index);
            load_sheet(&mut model, index, values, formulas, translate)?;
        } else {
            let data = book.worksheet_range(name).map_err(|e| e.to_string())?;
            let expressions = book.worksheet_formula(name).map_err(|e| e.to_string())?;
            load_sheet(&mut model, index, &data, &expressions, translate)?;
        }
    }
    model.evaluate();
    Ok((model, target.ok_or("Couldnt find the worksheet")?))
}

pub fn render<F: Copy>(
    book: Workbook,
    worksheet: &str,
    values: Range<Data>,
    formulas: Range<String>,
    mode: FormulaMode,
    mut encode_format: Option<impl FnMut(&Format) -> F>,
) -> Result<Vec<Vec<Cell<F>>>, String> {
    // Formula and value ranges can start at different absolute coordinates.
    let mut ranges = IntoIterator::into_iter([
        values.start().zip(values.end()),
        formulas.start().zip(formulas.end()),
    ])
    .flatten();
    let Some(((mut top, mut left), (mut bottom, mut right))) = ranges.next() else {
        return Ok(Vec::new());
    };
    for ((r, c), (end_r, end_c)) in ranges {
        top = top.min(r);
        left = left.min(c);
        bottom = bottom.max(end_r);
        right = right.max(end_c);
    }
    if (bottom - top + 1) as u64 * (right - left + 1) as u64 > calamine::MAX_CELLS as u64 {
        return Err("Worksheet exceeds cell limit".into());
    }
    let mut book = book;
    let styles = book.worksheet_style(worksheet).map_err(|e| e.to_string())?;
    let is_1904 = match &book {
        Sheets::Xlsx(b) => b.has_1904_epoch(),
        Sheets::Xls(b) => b.has_1904_epoch(),
        Sheets::Xlsb(b) => b.has_1904_epoch(),
        Sheets::Ods(_) => false,
    };
    let is_ods = matches!(book, Sheets::Ods(_));
    let calculation = if mode == FormulaMode::Calculate && !formulas.is_empty() {
        Some(calculate(book, worksheet, &values, &formulas)?)
    } else {
        None
    };
    // StyleRange borrows from a fixed palette. Its entries have stable addresses
    // for this render, and encoded terms must never outlive the calling NIF.
    let mut palette = HashMap::new();
    // Different palette entries can expose the same public format.
    let mut formats = HashMap::new();
    let mut rows = Vec::new();
    for r in top..=bottom {
        let mut row = Vec::new();
        for c in left..=right {
            let pos = (r, c);
            let style = styles.get(pos);
            let value = values.get_value(pos);
            let mut cell = match formulas.get_value(pos).filter(|s| !s.is_empty()) {
                None => Cell::from_data(value.unwrap_or(&Data::Empty), style),
                Some(text) => match &calculation {
                    None => Cell::text(
                        Kind::Formula,
                        if is_ods {
                            text.clone()
                        } else {
                            excel_formula(text)
                        },
                    ),
                    Some((model, sheet)) => {
                        let (r, c) = (r as i32 + 1, c as i32 + 1);
                        match model.get_cell_value_by_index(*sheet, r, c)? {
                            CellValue::None => Cell::empty(),
                            CellValue::String(s) => {
                                let kind = match model.get_cell_type(*sheet, r, c)? {
                                    ironcalc_base::types::CellType::ErrorValue => Kind::Error,
                                    _ => Kind::String,
                                };
                                Cell::text(kind, s)
                            }
                            CellValue::Number(n) => Cell::calculated(n, style, value, is_1904),
                            CellValue::Boolean(b) => Cell::boolean(b),
                        }
                    }
                },
            };
            if let (Some(encode), Some(style)) = (&mut encode_format, style) {
                cell.format = *palette.entry(std::ptr::from_ref(style)).or_insert_with(|| {
                    if style.is_empty() {
                        return None;
                    }
                    Some(
                        *formats
                            .entry(Format::from(style))
                            .or_insert_with_key(encode),
                    )
                });
            }
            row.push(cell);
        }
        rows.push(row);
    }
    Ok(rows)
}
