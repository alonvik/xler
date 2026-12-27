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

rustler::init!("Elixir.Xler.Native");
