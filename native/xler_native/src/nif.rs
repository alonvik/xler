use super::{get_worksheets_impl, parse_worksheet_impl, Cell, FormulaMode};
use rustler::{Atom, NifTuple};

mod atoms {
    rustler::atoms! {
        ok,
        error,
    }
}

#[derive(NifTuple)]
#[rustler(encode)]
struct VecResultTuple {
    lhs: Atom,
    rhs: ResultType,
}

#[derive(rustler::NifUntaggedEnum)]
#[rustler(encode)]
enum ResultType {
    StringVec(Vec<String>),
    Cells(Vec<Vec<Cell>>),
    StringVecVec(Vec<Vec<String>>),
    String(String),
}

// NIF wrapper functions
#[rustler::nif(schedule = "DirtyCpu")]
fn worksheets(filename: String) -> VecResultTuple {
    match get_worksheets_impl(&filename) {
        Ok(sheets) => VecResultTuple {
            lhs: atoms::ok(),
            rhs: ResultType::StringVec(sheets),
        },
        Err(error) => VecResultTuple {
            lhs: atoms::error(),
            rhs: ResultType::String(error),
        },
    }
}

#[rustler::nif(schedule = "DirtyCpu")]
fn parse(filename: String, worksheet: String, mode: FormulaMode, typed: bool) -> VecResultTuple {
    match parse_worksheet_impl(&filename, &worksheet, mode, typed) {
        Ok(data) => VecResultTuple {
            lhs: atoms::ok(),
            rhs: if typed {
                ResultType::Cells(data)
            } else {
                ResultType::StringVecVec(
                    data.into_iter()
                        .map(|row| row.into_iter().map(Cell::into_string).collect())
                        .collect(),
                )
            },
        },
        Err(error) => VecResultTuple {
            lhs: atoms::error(),
            rhs: ResultType::String(error),
        },
    }
}

rustler::init!("Elixir.Xler.Native");
