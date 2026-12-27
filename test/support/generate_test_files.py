#!/usr/bin/env python3
"""
Generate test Excel files for Xler test suite.

Requirements: pip install openpyxl

Run: python test/support/generate_test_files.py
"""

from datetime import date, datetime, time, timedelta
from io import BytesIO
from zipfile import ZipFile
from xml.etree import ElementTree
from pathlib import Path
from openpyxl import Workbook
from openpyxl.styles import Alignment, Border, Font, PatternFill, Side, Protection
from openpyxl.utils.datetime import MAC_EPOCH

# Get the project root directory
script_dir = Path(__file__).parent
test_data_dir = script_dir.parent / "data"

# Create test/data directory if it doesn't exist
test_data_dir.mkdir(parents=True, exist_ok=True)

def create_cell_types():
    """Include explicit styles, unstyled cells and formulas away from A1."""
    wb = Workbook()
    ws = wb.active
    ws.title = "Types"
    for col, value in enumerate(["00042", 42, -2.75, True, False, None, "#N/A", "日本語"], 2):
        ws.cell(3, col, value)
    for col, code in enumerate(["0.00%", '"$"#,##0.00', "# ?/?", "0.00E+00", "00000"], 2):
        ws.cell(4, col, 0.125).number_format = code
    ws["B4"].font = Font(name="Arial", size=12, bold=True, italic=True, color="FF336699")
    ws["B4"].fill = PatternFill("solid", fgColor="FFFFCC00")
    ws["B4"].alignment = Alignment(horizontal="center", wrap_text=True)
    ws["B4"].border = Border(left=Side(style="thin", color="FFFF0000"))
    ws["B4"].protection = Protection(locked=False)
    ws["G4"] = "=C3>0"
    ws["H4"] = '=IF(C3>0,"#N/A","ok")'
    ws["I4"] = "=1/0"
    wb.save(test_data_dir / "cell_types.xlsx")

def create_dates():
    """Store real Excel serials and ISO cells for the same values."""
    for filename in ["dates.xlsx", "dates_iso.xlsx", "dates_1904.xlsx"]:
        wb = Workbook()
        wb.iso_dates = filename == "dates_iso.xlsx"
        if filename == "dates_1904.xlsx":
            wb.epoch = MAC_EPOCH
        wb.active.append([date(2024, 2, 29), time(12, 30, 45, 125000),
                          datetime(2024, 2, 29, 12, 30, 45, 125000), 45351, 0.5])
        wb.active.append([date(2024, 3, 1), time(0), datetime(2024, 3, 1),
                          timedelta(hours=36), "45351"])
        wb.active.append([date(1904, 1, 1), time(18, 30), datetime(1904, 1, 1, 6),
                          timedelta(minutes=5, seconds=3, milliseconds=25), "plain text"])
        if filename == "dates.xlsx":
            ws = wb.create_sheet("Calculated")
            ws.append([date(2024, 2, 29), "=A1+1", "=A1+0.5", "=A1*2"])
            ws["B1"].number_format = "yyyy-mm-dd"
            ws["C1"].number_format = "yyyy-mm-dd hh:mm:ss"
        filepath = test_data_dir / filename
        wb.save(filepath)
        print(f"✓ Created {filepath}")

def create_empty_sheet():
    """Create an Excel file with an empty worksheet."""
    wb = Workbook()
    ws = wb.active
    ws.title = "Sheet1"
    # Leave it empty - no data added
    filepath = test_data_dir / "empty_sheet.xlsx"
    wb.save(filepath)
    print(f"✓ Created {filepath}")

def create_single_cell():
    """Create an Excel file with a single cell containing 'test'."""
    wb = Workbook()
    ws = wb.active
    ws.title = "Sheet1"
    ws['A1'] = "test"
    filepath = test_data_dir / "single_cell.xlsx"
    wb.save(filepath)
    print(f"✓ Created {filepath}")

def create_multiple_sheets():
    """Create an Excel file with 3 different sheets."""
    wb = Workbook()

    # First sheet
    ws1 = wb.active
    ws1.title = "Sheet1"
    ws1.append(["ID", "Name", "Value"])
    ws1.append([1, "Alice", 100])
    ws1.append([2, "Bob", 200])

    # Second sheet
    ws2 = wb.create_sheet("Data")
    ws2.append(["Product", "Price", "Quantity"])
    ws2.append(["Widget", 10.50, 5])
    ws2.append(["Gadget", 25.00, 3])

    # Third sheet
    ws3 = wb.create_sheet("Summary")
    ws3.append(["Total Items", "Total Value"])
    ws3.append([8, 356.50])

    filepath = test_data_dir / "multiple_sheets.xlsx"
    wb.save(filepath)
    print(f"✓ Created {filepath}")

def create_unicode_data():
    """Create an Excel file with Unicode content including Japanese and emoji."""
    wb = Workbook()
    ws = wb.active
    ws.title = "Sheet1"
    ws.append(["Language", "Text"])
    ws.append(["English", "Hello World"])
    ws.append(["Japanese", "日本語"])
    ws.append(["French", "Bonjour"])
    ws.append(["Emoji", "🎉 émoji 🚀"])
    ws.append(["Chinese", "你好"])
    ws.append(["Arabic", "مرحبا"])

    filepath = test_data_dir / "unicode_data.xlsx"
    wb.save(filepath)
    print(f"✓ Created {filepath}")

def create_invalid_text_file():
    """Create a plain text file (not an Excel file) for testing error handling."""
    filepath = test_data_dir / "invalid.txt"
    with open(filepath, 'w') as f:
        f.write("This is not an Excel file.\n")
        f.write("It's just plain text.\n")
    print(f"✓ Created {filepath}")

def create_special_chars():
    """Create an Excel file with special characters in sheet names and data."""
    wb = Workbook()

    # Sheet with special characters (Excel has limitations on sheet names)
    ws = wb.active
    ws.title = "Data & Stats"
    ws.append(["Name", "Value", "Notes"])
    ws.append(["Item-1", "100", "Special: @#$%"])
    ws.append(["Item/2", "200", "Path: C:\\test\\file"])
    ws.append(["Item (3)", "300", "Brackets: [test]"])

    filepath = test_data_dir / "special_chars.xlsx"
    wb.save(filepath)
    print(f"✓ Created {filepath}")

def create_formulas():
    """Include both uncached formulas and a deliberately stale result."""
    wb = Workbook()
    ws = wb.active
    ws.title = "Totals"
    ws["B2"] = "=SUM(C2:C3)"
    ws["C2"] = 2
    ws["C3"] = 3
    ws["D2"] = "=B2*'Other data'!A1"
    ws["D3"] = '=IF(D2>5,"yes","no")'
    wb.create_sheet("Other data")["A1"] = "=2+2"
    wb.create_sheet("Errors")["A1"] = "=1/0"
    buffer = BytesIO()
    wb.save(buffer)

    # Openpyxl leaves formula results blank. Give Other data!A1 a stale cache.
    with ZipFile(buffer) as source, ZipFile(test_data_dir / "formulas.xlsx", "w") as output:
        for part in source.infolist():
            data = source.read(part)
            if part.filename == "xl/worksheets/sheet2.xml":
                sheet = ElementTree.fromstring(data)
                sheet.find(".//{*}c[@r='A1']/{*}v").text = "99"
                data = ElementTree.tostring(sheet)
            output.writestr(part, data)

def write_ods(filename, content):
    mime = "application/vnd.oasis.opendocument.spreadsheet"
    manifest = f"""<manifest:manifest
      xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
      <manifest:file-entry manifest:full-path="/" manifest:media-type="{mime}"/>
      <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
    </manifest:manifest>"""
    with ZipFile(test_data_dir / filename, "w") as output:
        output.writestr("mimetype", mime)
        output.writestr("META-INF/manifest.xml", manifest)
        output.writestr("content.xml", content)

def create_ods_dates():
    write_ods("dates.ods", """<office:document-content office:version="1.2"
      xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
      xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0">
      <office:body><office:spreadsheet>
        <table:table table:name="Dates">
          <table:table-row>
            <table:table-cell office:value-type="date" office:date-value="2024-02-29"/>
            <table:table-cell office:value-type="date" office:date-value="2024-02-29T00:00:00"/>
            <table:table-cell office:value-type="time" office:time-value="PT12H30M45S"/>
            <table:table-cell office:value-type="time" office:time-value="PT36H"/>
            <table:table-cell office:value-type="float" office:value="45351"/>
          </table:table-row>
        </table:table>
      </office:spreadsheet></office:body>
    </office:document-content>""")

def create_ods_formulas():
    """Write OpenFormula expressions with stale and absent cached results."""
    content = """<office:document-content office:version="1.2"
      xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
      xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
      xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2">
      <office:body><office:spreadsheet>
        <table:table table:name="Totals">
          <table:table-row>
            <table:table-cell office:value-type="float" office:value="2"/>
            <table:table-cell table:formula="of:=SUM([.A1:.A2])"
              office:value-type="float" office:value="99"/>
            <table:table-cell table:formula="of:=[.$B$1]*[$'Other data'.A1]"/>
          </table:table-row>
          <table:table-row>
            <table:table-cell office:value-type="float" office:value="3"/>
            <table:table-cell table:formula='of:=IF([.C1]&gt;5;"yes;[.A1]";"no")'/>
            <table:table-cell table:formula="of:=1/0"/>
          </table:table-row>
        </table:table>
        <table:table table:name="Other data">
          <table:table-row>
            <table:table-cell table:formula="of:=2+2"/>
          </table:table-row>
        </table:table>
      </office:spreadsheet></office:body>
    </office:document-content>"""
    write_ods("formulas.ods", content)

def main():
    """Generate all test files."""
    print("Generating test Excel files...")
    print(f"Output directory: {test_data_dir.absolute()}\n")

    try:
        create_cell_types()
        create_dates()
        create_empty_sheet()
        create_single_cell()
        create_multiple_sheets()
        create_unicode_data()
        create_invalid_text_file()
        create_special_chars()
        create_formulas()
        create_ods_dates()
        create_ods_formulas()

        print(f"\n✓ Successfully generated 13 test files in {test_data_dir}")
        print("\nFiles created:")
        print("  - cell_types.xlsx      (values and formatting)")
        print("  - dates.xlsx, dates_1904.xlsx and dates_iso.xlsx (dates, times and datetimes)")
        print("  - dates.ods            (OpenDocument date and time values)")
        print("  - formulas.ods         (OpenFormula expressions)")
        print("  - formulas.xlsx        (uncached and stale formulas)")
        print("  - empty_sheet.xlsx     (empty worksheet)")
        print("  - single_cell.xlsx     (single cell with 'test')")
        print("  - multiple_sheets.xlsx (3 sheets with sample data)")
        print("  - unicode_data.xlsx    (Unicode and emoji content)")
        print("  - invalid.txt          (plain text file)")
        print("  - special_chars.xlsx   (special characters in names)")

    except Exception as e:
        print(f"\n✗ Error generating test files: {e}")
        raise

if __name__ == "__main__":
    main()
