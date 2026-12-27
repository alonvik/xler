extern crate calamine;
extern crate lazy_static;
extern crate rustler;

use calamine::{open_workbook_auto, Reader};
use rustler::{Atom, NifTuple};

mod cell;
use cell::Cell;
mod formulas;
use formulas::FormulaMode;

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

// Testable core logic (not NIF functions)
fn get_worksheets_impl(filename: &str) -> Result<Vec<String>, String> {
    match open_workbook_auto(filename) {
        Err(error) => Err(format!("{}", error)),
        Ok(workbook) => Ok(workbook.sheet_names()),
    }
}

fn parse_worksheet_impl(
    filename: &str,
    worksheet: &str,
    mode: FormulaMode,
    typed: bool,
) -> Result<Vec<Vec<Cell>>, String> {
    let mut excel = open_workbook_auto(filename).map_err(|e| e.to_string())?;
    let values = excel
        .worksheet_range(worksheet)
        .map_err(|_| "Couldnt find the worksheet")?;
    let formulas = if mode == FormulaMode::Cached {
        calamine::Range::empty()
    } else {
        excel
            .worksheet_formula(worksheet)
            .map_err(|e| e.to_string())?
    };
    formulas::render(excel, worksheet, values, formulas, mode, typed)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // Helper to get test file path from Rust tests
    fn test_file_path(filename: &str) -> String {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let mut path = PathBuf::from(manifest_dir);
        path.push("../../test/data");
        path.push(filename);
        path.to_str().unwrap().to_string()
    }

    // Tests for get_worksheets_impl function
    #[test]
    fn test_worksheets_valid_file() {
        let result = get_worksheets_impl(&test_file_path("sample.xlsx"));
        assert!(result.is_ok());
        let sheets = result.unwrap();
        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets[0], "Sheet1");
    }

    #[test]
    fn test_worksheets_nonexistent_file() {
        let result = get_worksheets_impl(&test_file_path("nonexistent.xlsx"));
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.is_empty(), "Error message should not be empty");
    }

    #[test]
    fn test_worksheets_invalid_file() {
        let result = get_worksheets_impl(&test_file_path("invalid.txt"));
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.is_empty(), "Error message should not be empty");
    }

    #[test]
    fn test_worksheets_preserve_workbook_order() {
        let sheets = get_worksheets_impl(&test_file_path("multiple_sheets.xlsx")).unwrap();
        assert_eq!(sheets, ["Sheet1", "Data", "Summary"]);
    }

    #[test]
    fn test_worksheets_empty_sheet() {
        let result = get_worksheets_impl(&test_file_path("empty_sheet.xlsx"));
        assert!(result.is_ok());
        let sheets = result.unwrap();
        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets[0], "Sheet1");
    }

    // Tests for parse_worksheet_impl function
    #[test]
    fn test_parse_valid_worksheet() {
        let result = parse_worksheet_impl(
            &test_file_path("sample.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_ok());
        let data = result.unwrap();
        assert_eq!(data.len(), 701, "Expected 701 rows");
        assert!(!data[0].is_empty(), "First row should have columns");
    }

    #[test]
    fn test_parse_nonexistent_file() {
        let result = parse_worksheet_impl(
            &test_file_path("nonexistent.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.is_empty(), "Error message should not be empty");
    }

    #[test]
    fn test_parse_invalid_worksheet_name() {
        let result = parse_worksheet_impl(
            &test_file_path("sample.xlsx"),
            "NonExistentSheet",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(!error.is_empty(), "Error message should not be empty");
    }

    #[test]
    fn test_parse_empty_worksheet() {
        let result = parse_worksheet_impl(
            &test_file_path("empty_sheet.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_ok());
        // Empty sheet should parse successfully (even if empty)
        let _data = result.unwrap();
    }

    #[test]
    fn test_parse_single_cell() {
        let result = parse_worksheet_impl(
            &test_file_path("single_cell.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_ok());
        let data = result.unwrap();
        assert_eq!(data.len(), 1, "Should have one row");
        assert_eq!(data[0].len(), 1, "Should have one column");
        assert!(matches!(&data[0][0].value, Some(cell::Value::Text(s)) if s == "test"));
    }

    #[test]
    fn test_parse_unicode_content() {
        let result = parse_worksheet_impl(
            &test_file_path("unicode_data.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_ok());
        let data = result.unwrap();
        assert!(!data.is_empty(), "Should have data");
        // Check that Unicode is preserved
        let has_unicode = data.iter().any(|row| {
            row.iter()
                .any(|cell| matches!(&cell.value, Some(cell::Value::Text(s)) if s.contains("日本語") || s.contains("🎉")))
        });
        assert!(has_unicode, "Unicode content should be preserved");
    }

    #[test]
    fn test_parse_multiple_sheets_individually() {
        let sheet1 = parse_worksheet_impl(
            &test_file_path("multiple_sheets.xlsx"),
            "Sheet1",
            FormulaMode::Calculate,
            true,
        );
        let data = parse_worksheet_impl(
            &test_file_path("multiple_sheets.xlsx"),
            "Data",
            FormulaMode::Calculate,
            true,
        );
        let summary = parse_worksheet_impl(
            &test_file_path("multiple_sheets.xlsx"),
            "Summary",
            FormulaMode::Calculate,
            true,
        );

        assert!(sheet1.is_ok());
        assert!(data.is_ok());
        assert!(summary.is_ok());

        // Verify each has data
        assert!(!sheet1.unwrap().is_empty());
        assert!(!data.unwrap().is_empty());
        assert!(!summary.unwrap().is_empty());
    }

    #[test]
    fn test_parse_special_characters() {
        let result = parse_worksheet_impl(
            &test_file_path("special_chars.xlsx"),
            "Data & Stats",
            FormulaMode::Calculate,
            true,
        );
        assert!(result.is_ok());
        let data = result.unwrap();
        assert!(!data.is_empty(), "Should have data with special chars");
    }
}
