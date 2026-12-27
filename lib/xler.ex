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
    with {:ok, typed, mode} <- parse_options(options) do
      Native.parse(filename, worksheet, mode, typed)
    end
  end

  def parse(_, _, _), do: {:error, "not a string"}

  @doc """
  Parses a list of `{filename, worksheet}` pairs concurrently, returning one
  `{:ok, rows}` or `{:error, reason}` per pair in input order.

  Accepts the same `:typed` and `:formulas` options as `parse/3`, plus
  `:max_concurrency` (a positive integer, default 4). Each worker opens its
  own workbook. Typed results share format maps in the calling process.
  Invalid batch arguments or options return a single `{:error, reason}`.

      Xler.parse_many([{"sales.xlsx", "Orders"}, {"sales.xlsx", "Totals"}],
        max_concurrency: 2
      )
  """
  @spec parse_many([{String.t(), String.t()}], keyword()) ::
          [{:ok, [[t() | String.t()]]} | {:error, String.t()}] | {:error, String.t()}
  def parse_many(requests, options \\ []) do
    with true <- is_list(requests) and Keyword.keyword?(options),
         {limit, rest} <- Keyword.pop_first(options, :max_concurrency, 4),
         true <- is_integer(limit) and limit > 0,
         {:ok, typed, mode} <- parse_options(rest) do
      requests
      |> Task.async_stream(&parse_request(&1, typed, mode),
        max_concurrency: limit,
        ordered: true,
        timeout: :infinity
      )
      |> Enum.map(fn {:ok, result} -> expand_result(result) end)
    else
      false -> {:error, "expected a list of requests and a positive max_concurrency"}
      {:error, _} = error -> error
    end
  end

  defp parse_request({file, sheet}, typed, mode) when is_binary(file) and is_binary(sheet) do
    cond do
      not (String.valid?(file) and String.valid?(sheet)) ->
        {:error, "expected UTF-8 filename and worksheet"}

      typed ->
        Native.parse_compact(file, sheet, mode)

      true ->
        Native.parse(file, sheet, mode, false)
    end
  end

  defp parse_request(_, _, _), do: {:error, "expected a {filename, worksheet} pair of strings"}

  defp expand_result({:ok, rows, formats}) do
    palette = List.to_tuple(formats)

    cells =
      Enum.map(rows, fn row ->
        Enum.map(row, fn {type, value, index} ->
          %__MODULE__{type: type, value: value, format: elem(palette, index)}
        end)
      end)

    {:ok, cells}
  end

  defp expand_result(result), do: result

  defp parse_options(options) do
    if Keyword.keyword?(options) and
         Enum.all?(options, fn
           {:typed, value} -> is_boolean(value)
           {:formulas, mode} -> mode in [:calculate, :formula, :cached]
           _ -> false
         end) and Enum.uniq(Keyword.keys(options)) == Keyword.keys(options) do
      {:ok, Keyword.get(options, :typed, true), Keyword.get(options, :formulas, :calculate)}
    else
      {:error, "expected typed: true or false and formulas: :calculate, :formula or :cached"}
    end
  end
end
