defmodule Xler do
  alias Xler.Native

  @moduledoc """
  Reads spreadsheets. Each cell has a value, a type, and optional formatting
  metadata from the workbook.
  """

  defstruct [:value, :type, :format]

  @type cell_type ::
          :integer
          | :float
          | :string
          | :boolean
          | :date
          | :time
          | :datetime
          | :duration
          | :error
          | :empty
          | :formula
  @type t :: %__MODULE__{
          value: integer() | float() | boolean() | String.t() | nil,
          type: cell_type(),
          format: map() | nil
        }

  @doc """
  Returns worksheet names in the order the tabs appear in the workbook.

  ## Examples

      iex> Xler.worksheets("file.xls")
      {:ok, ["Sheet 1"]}

  """
  def worksheets(filename) when is_binary(filename), do: filename |> Native.worksheets()
  def worksheets(_), do: {:error, "not a string"}

  @doc """
  Returns worksheet rows as lists of `%Xler{}` cells by default.
  Pass `typed: false` for rows of strings with empty cells represented by `""`.

  Dates, times, datetimes and durations use ISO 8601 strings. Numeric and
  boolean values retain native types. Empty cells have a `nil` value.
  The `format` map contains the number format and available styling for
  XLSX, XLSM and XLAM cells. It is `nil` when Calamine exposes no style.

  The `:formulas` option controls how formula cells are read:

    * `:calculate` (default) evaluates Excel and OpenDocument formulas with IronCalc.
    * `:formula` returns the formula text, including the leading `=` for Excel.
    * `:cached` reads the values saved in the file, which may be stale or missing.

  Calculation uses the workbook's cell data across sheets. OpenDocument references
  and argument separators are translated for calculation. The `:formula` option
  preserves the original OpenFormula text. Unsupported functions may return
  spreadsheet errors.

  ## Examples

      iex> Xler.parse("file.xlsx", "Sheet 1")
      {:ok, [[%Xler{value: 2, type: :integer, format: nil}]]}

      iex> Xler.parse("file.xlsx", "Sheet 1", typed: false, formulas: :formula)
      {:ok, [["2", "3", "=A1+B1"]]}

  """
  def parse(filename, worksheet, options \\ [])

  def parse(filename, worksheet, options) when is_binary(filename) and is_binary(worksheet) do
    if Keyword.keyword?(options) and
         Enum.all?(options, fn
           {:typed, value} -> is_boolean(value)
           {:formulas, mode} -> mode in [:calculate, :formula, :cached]
           _ -> false
         end) and Enum.uniq(Keyword.keys(options)) == Keyword.keys(options) do
      Native.parse(
        filename,
        worksheet,
        Keyword.get(options, :formulas, :calculate),
        Keyword.get(options, :typed, true)
      )
    else
      {:error, "expected typed: true or false and formulas: :calculate, :formula or :cached"}
    end
  end

  def parse(_, _, _), do: {:error, "not a string"}
end
