defmodule Xler.ParseManyTest do
  use ExUnit.Case, async: true

  defp file(name), do: Path.join([__DIR__, "data", name])

  test "matches single parses in order across formats, duplicates, empty sheets and errors" do
    requests = [
      {file("sample.xlsx"), "Sheet1"},
      {file("formulas.xlsx"), "Totals"},
      {file("formulas.ods"), "Totals"},
      {file("missing.xlsx"), "Sheet1"},
      {file("empty_sheet.xlsx"), "Sheet1"},
      {file("dates.xlsx"), "Missing"},
      {file("cell_types.xlsx"), "Types"},
      {file("formulas.xlsx"), "Totals"}
    ]

    for typed <- [true, false], mode <- [:calculate, :formula, :cached] do
      options = [typed: typed, formulas: mode]
      expected = Enum.map(requests, fn {f, s} -> Xler.parse(f, s, options) end)
      assert Xler.parse_many(requests, [max_concurrency: 2] ++ options) === expected
    end
  end

  test "reuses each worksheet's format maps in the calling process" do
    requests = [{file("dates.xlsx"), "Sheet"}, {file("cell_types.xlsx"), "Types"}]

    assert [{:ok, [[date, time | _], [next_date | _] | _]}, {:ok, [_, [percent | _]]}] =
             Xler.parse_many(requests)

    assert %{number_format: "yyyy-mm-dd"} = date.format
    assert :erts_debug.same(date.format, next_date.format)
    refute date.format == time.format
    assert percent.format.number_format == "0.00%"
  end

  test "handles empty batches and isolates malformed entries" do
    assert Xler.parse_many([]) == []

    assert [{:error, _}, {:error, _}, {:ok, [["test"]]}] =
             Xler.parse_many(
               [:invalid, {<<255>>, "Sheet1"}, {file("single_cell.xlsx"), "Sheet1"}],
               typed: false,
               max_concurrency: 1
             )
  end

  test "rejects invalid batch arguments and duplicate options" do
    assert {:error, _} = Xler.parse_many(nil)

    for opts <- [
          nil,
          [max_concurrency: 0],
          [max_concurrency: 1.5],
          [max_concurrency: 1, max_concurrency: 2],
          [typed: :yes],
          [formulas: :bad],
          [typed: true, typed: false],
          [unknown: true]
        ] do
      assert {:error, _} = Xler.parse_many([], opts)
    end
  end
end
