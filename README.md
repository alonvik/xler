# Xler

Xler reads spreadsheets with Calamine and evaluates formulas with IronCalc.

**Calamine supports:**

- excel (xls, xlsx, xlsm, xlsb, xla, xlam)
- opendocument spreadsheets (ods)

## Installation

If [available in Hex](https://hex.pm/docs/publish), the package can be installed
by adding `xler` to your list of dependencies in `mix.exs`:

```elixir
def deps do
  [
    {:xler, "~> 0.6.0"}
  ]
end
```

Documentation can be generated with [ExDoc](https://github.com/elixir-lang/ex_doc)
and published on [HexDocs](https://hexdocs.pm). Once published, the docs can
be found at [https://hexdocs.pm/xler](https://hexdocs.pm/xler).

## Worksheets

To get the worksheets of a file you use:

```elixir
Xler.worksheets("filename.xls")
```

and it will return as a tuple:

```elixir
{:ok, ["Sheet 1"]}
```

## Parse

`Xler.parse/2` returns rows of `%Xler{}` cells. Each cell has its own type, so
a single column can contain a text heading, numbers and blanks.

```elixir
Xler.parse("sales.xlsx", "Sheet 1")
# {:ok, [[%Xler{value: "Units", type: :string, format: nil}],
#        [%Xler{value: 42, type: :integer, format: nil}]]}

Xler.parse("sales.xlsx", "Sheet 1", typed: false)
# {:ok, [["Units"], ["42"]]}
```

Pass `typed: false` for string rows. Empty cells become `""`, and dates and
times still use ISO 8601. Both modes preserve the worksheet's row and column
positions within the returned range.

| Cell type | Example value |
| --- | --- |
| `:string` | `"00042"` |
| `:integer` | `42` |
| `:float` | `0.125` |
| `:boolean` | `true` |
| `:empty` | `nil` |
| `:error` | `"#DIV/0!"` |
| `:date` | `"2024-02-29"` |
| `:time` | `"12:30:45.125"` |
| `:datetime` | `"2024-02-29T12:30:45.125"` |
| `:duration` | `"PT36H"` |
| `:formula` with `formulas: :formula` | `"=A1+B1"` |

Whole numbers within the safe integer range of a double become integers.
Percentages, currency, fractions and scientific notation are number formats.
For example, a cell displayed as `12.50%` has `value: 0.125`, `type: :float`
and `format.number_format` equal to `"0.00%"`.

### Parsing several worksheets

`Xler.parse_many/2` returns one `{:ok, rows}` or `{:error, reason}` per request
in input order. A failed worksheet does not discard the other results.

```elixir
Xler.parse_many(
  [{"sales.xlsx", "Orders"}, {"sales.xlsx", "Totals"}, {"costs.xlsx", "Summary"}],
  max_concurrency: 2,
  formulas: :calculate
)
```

The batch accepts the same `typed` and `formulas` options as `parse/3`.
Invalid batch options return a single `{:error, reason}`. Each worker opens
its own workbook. Up to four workers run by default. Lower `max_concurrency`
for large workbooks. All returned rows remain in memory.

For typed cells, workers send a format table and cell indices. The caller
rebuilds the cells with shared format maps. Call `parse_many/2` in the
process that will use the results, since sending the reconstructed rows
to another process can copy the maps again.

### Formatting availability

The `format` map contains `number_format`, `format_id`, `font`, `fill`,
`alignment`, `borders` and `protection`. Missing properties are `nil`.
Xler uses the styles exposed by Calamine for XLSX, XLSM and XLAM files.
When no style is available, the entire `format` field is `nil`.

For XLS, XLA and XLSB, Calamine identifies temporal cells but does not expose
their detailed styles. Xler treats a serial below one day as a time, a whole
day as a date and a day with a time component as a datetime. A midnight
datetime can therefore appear as a date. Excel dates use the workbook's
1900 or 1904 date system. ODS date and datetime values retain their ISO
strings. ODS clock times and elapsed times both arrive as ISO durations.

### Formulas

`Xler.parse/2` calculates Excel and OpenDocument formulas by default. To choose what a formula
cell returns, pass the `:formulas` option. For example, if A1 contains 2, B1
contains 3, and C1 contains `=A1+B1`:

```elixir
Xler.parse("totals.xlsx", "Sheet1", typed: false)
# {:ok, [["2", "3", "5"]]}

Xler.parse("totals.xlsx", "Sheet1", formulas: :formula, typed: false)
# {:ok, [["2", "3", "=A1+B1"]]}
```

Use `formulas: :calculate` to request calculation explicitly. Xler evaluates
cell references across sheets in memory with IronCalc and leaves the file
unchanged. In typed mode, calculated and cached cells carry the result type.
Spreadsheet errors such as `#DIV/0!` have type `:error`. Some Excel
functions and workbook features such as named ranges and external links are
unsupported.

Use `formulas: :cached` to read saved results,
which may be outdated or missing.

For ODS files, Xler translates OpenFormula cell references, ranges, and
argument separators before calculation. For example, `of:=SUM([.A1:.A3];5)`
is evaluated as `=SUM(A1:A3,5)`. Use `formulas: :formula` to read the original
OpenFormula text. ODS-specific functions and ranges spanning multiple sheets
are unsupported.
