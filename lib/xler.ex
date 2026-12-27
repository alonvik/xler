defmodule Xler do
  alias Xler.Native

  @moduledoc """
  Documentation for Xler.
  """

  @doc """
  Returns worksheet names in the order the tabs appear in the workbook.

  ## Examples

      iex> Xler.worksheets("file.xls")
      {:ok, ["Sheet 1"]}

  """
  def worksheets(filename) when is_binary(filename), do: filename |> Native.worksheets()
  def worksheets(_), do: {:error, "not a string"}

  @doc """
  Returns worksheet rows as lists of strings.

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
      {:ok, [["2", "3", "5"]]}

      iex> Xler.parse("file.xlsx", "Sheet 1", formulas: :formula)
      {:ok, [["2", "3", "=A1+B1"]]}

  """
  def parse(filename, worksheet, options \\ [])

  def parse(filename, worksheet, options) when is_binary(filename) and is_binary(worksheet) do
    case options do
      [] ->
        Native.parse(filename, worksheet, :calculate)

      [formulas: mode] when mode in [:calculate, :formula, :cached] ->
        Native.parse(filename, worksheet, mode)

      _ ->
        {:error, "expected formulas: :calculate, :formula or :cached"}
    end
  end

  def parse(_, _, _), do: {:error, "not a string"}
end
