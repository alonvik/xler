mod ods;

use calamine::{CellType, Data, Range, Reader, Sheets};
use ironcalc_base::{cell::CellValue, Model};
use std::{fs::File, io::BufReader};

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

pub fn render(
    book: Workbook,
    worksheet: &str,
    values: Range<Data>,
    formulas: Range<String>,
    mode: FormulaMode,
) -> Result<Vec<Vec<String>>, String> {
    // Uncached formulas can extend beyond every edge of the value range.
    let (mut top, mut left) = formulas.start().unwrap();
    let (mut bottom, mut right) = formulas.end().unwrap();
    if let (Some((r, c)), Some((end_r, end_c))) = (values.start(), values.end()) {
        top = top.min(r);
        left = left.min(c);
        bottom = bottom.max(end_r);
        right = right.max(end_c);
    }
    if (bottom - top + 1) as u64 * (right - left + 1) as u64 > calamine::MAX_CELLS as u64 {
        return Err("Worksheet exceeds cell limit".into());
    }
    let mut rows =
        vec![vec![String::new(); (right - left + 1) as usize]; (bottom - top + 1) as usize];
    for ((r, c), value) in cells(&values) {
        rows[(r - top) as usize][(c - left) as usize] = value.to_string();
    }
    let is_ods = matches!(book, Sheets::Ods(_));
    let calculation = if mode == FormulaMode::Calculate {
        Some(calculate(book, worksheet, &values, &formulas)?)
    } else {
        None
    };
    for ((r, c), text) in cells(&formulas) {
        rows[(r - top) as usize][(c - left) as usize] = match &calculation {
            None if is_ods => text.clone(),
            None => excel_formula(text),
            Some((model, sheet)) => {
                match model.get_cell_value_by_index(*sheet, r as i32 + 1, c as i32 + 1)? {
                    CellValue::None => String::new(),
                    CellValue::String(s) => s,
                    CellValue::Number(n) => n.to_string(),
                    CellValue::Boolean(b) => b.to_string(),
                }
            }
        };
    }
    Ok(rows)
}
