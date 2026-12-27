# Xler

Xler uses the Calamine Rust library to get contents of Excel files.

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

To get the data of a worksheet you use:

```elixir
Xler.parse("filename.xls", "Sheet 1")
```

and it will return as a tuple:

```elixir
{:ok, [["Date", "Time"]]}
```

### Formulas

`Xler.parse/2` calculates Excel formulas by default. To choose what a formula
cell returns, pass the `:formulas` option. For example, if A1 contains 2, B1
contains 3, and C1 contains `=A1+B1`:

```elixir
Xler.parse("totals.xlsx", "Sheet1")
# {:ok, [["2", "3", "5"]]}

Xler.parse("totals.xlsx", "Sheet1", formulas: :formula)
# {:ok, [["2", "3", "=A1+B1"]]}
```

Use `formulas: :calculate` to request calculation explicitly. Xler evaluates
cell references across sheets in memory with IronCalc and leaves the file
unchanged. Spreadsheet errors such as `#DIV/0!` appear as strings. Some Excel
functions and workbook features such as named ranges and external links are
unsupported.

Use `formulas: :cached` for the previous behavior. This reads saved results,
which may be outdated or missing. For OpenDocument sheets containing formulas,
choose `:cached` or `:formula` because calculation requires Excel formula syntax.
