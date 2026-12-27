use super::{get_worksheets_impl, parse_worksheet_impl, Cell, Format, FormulaMode};
use rustler::{Encoder, Env, Term};

mod atoms {
    rustler::atoms! {
        ok,
        error,
    }
}

#[rustler::nif(schedule = "DirtyCpu")]
fn worksheets(env: Env, filename: String) -> Term {
    match get_worksheets_impl(&filename) {
        Ok(sheets) => (atoms::ok(), sheets).encode(env),
        Err(error) => (atoms::error(), error).encode(env),
    }
}

#[rustler::nif(schedule = "DirtyCpu")]
fn parse(env: Env, filename: String, worksheet: String, mode: FormulaMode, typed: bool) -> Term {
    let encode_format = typed.then_some(|format: &Format| format.encode(env));
    match parse_worksheet_impl(&filename, &worksheet, mode, encode_format) {
        Ok(data) if typed => (atoms::ok(), data).encode(env),
        Ok(data) => {
            let rows: Vec<Vec<String>> = data
                .into_iter()
                .map(|row| row.into_iter().map(Cell::into_string).collect())
                .collect();
            (atoms::ok(), rows).encode(env)
        }
        Err(error) => (atoms::error(), error).encode(env),
    }
}

// BEAM messages copy repeated maps. Send one palette per worksheet and only
// small integer indices in the cells, reserving index zero for unstyled cells.
#[rustler::nif(schedule = "DirtyCpu")]
fn parse_compact(env: Env, filename: String, worksheet: String, mode: FormulaMode) -> Term {
    let mut palette = vec![rustler::types::atom::nil().encode(env)];
    let index = |format: &Format| {
        palette.push(format.encode(env));
        palette.len() - 1
    };
    match parse_worksheet_impl(&filename, &worksheet, mode, Some(index)) {
        Ok(data) => {
            let rows: Vec<_> = data
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|cell| (cell.r#type, cell.value, cell.format.unwrap_or(0)))
                        .collect::<Vec<_>>()
                        .encode(env)
                })
                .collect();
            (atoms::ok(), rows, palette).encode(env)
        }
        Err(error) => (atoms::error(), error).encode(env),
    }
}

rustler::init!("Elixir.Xler.Native");
