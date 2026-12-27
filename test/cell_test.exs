defmodule Xler.CellTest do
  use ExUnit.Case, async: true

  defp file(name), do: Path.join([__DIR__, "data", name])

  test "cells sharing a style reuse the same format map across rows" do
    assert {:ok, [[date, time | _], [next_date | _] | _]} =
             Xler.parse(file("dates.xlsx"), "Sheet")

    assert %{number_format: "yyyy-mm-dd"} = date.format
    assert :erts_debug.same(date.format, next_date.format)
    refute date.format == time.format
    refute date.value == next_date.value
  end

  test "preserves the underlying cell types, including errors and blanks" do
    path = file("cell_types.xlsx")
    assert {:ok, [values, results]} = Xler.parse(path, "Types")

    assert [
             %Xler{type: :string, value: "00042"},
             %Xler{type: :integer, value: 42},
             %Xler{type: :float, value: -2.75},
             %Xler{type: :boolean, value: true},
             %Xler{type: :boolean, value: false},
             %Xler{type: :empty, value: nil},
             %Xler{type: :error, value: "#N/A"},
             %Xler{type: :string, value: "日本語"}
           ] = values

    assert [
             %Xler{type: :boolean, value: true},
             %Xler{type: :string, value: "#N/A"},
             %Xler{type: :error, value: "#DIV/0!"}
           ] = Enum.drop(results, 5)

    assert Xler.parse(path, "Types", typed: false) ==
             {:ok,
              [
                ["00042", "42", "-2.75", "true", "false", "", "#N/A", "日本語"],
                ["0.125", "0.125", "0.125", "0.125", "0.125", "true", "#N/A", "#DIV/0!"]
              ]}
  end

  test "retains numeric values and exposes number formats and visual styles" do
    assert {:ok, [_, row]} = Xler.parse(file("cell_types.xlsx"), "Types", typed: true)
    numbers = Enum.take(row, 5)
    assert Enum.all?(numbers, &match?(%Xler{value: 0.125, type: :float}, &1))

    assert Enum.map(numbers, & &1.format.number_format) ==
             ["0.00%", ~s("$"#,##0.00), "# ?/?", "0.00E+00", "00000"]

    assert %{
             format_id: 10,
             font: %{bold: true, italic: true, color: "#336699"},
             fill: %{foreground: "#FFCC00"},
             alignment: %{horizontal: "Center", wrap_text: true},
             borders: %{left: %{style: "Thin", color: "#FF0000"}},
             protection: %{locked: false}
           } = hd(row).format
  end

  test "reads Excel dates in either epoch and ISO cells without treating ordinary numbers as dates" do
    for name <- ["dates.xlsx", "dates_1904.xlsx", "dates_iso.xlsx"] do
      path = file(name)
      assert {:ok, [first, second, third]} = Xler.parse(path, "Sheet")

      assert [
               %Xler{type: :date, value: "2024-02-29"},
               %Xler{type: :time, value: "12:30:45.125"},
               %Xler{type: :datetime, value: "2024-02-29T12:30:45.125"},
               %Xler{type: :integer, value: 45351},
               %Xler{type: :float, value: 0.5}
             ] = first

      assert [
               %Xler{type: :date, value: "2024-03-01"},
               %Xler{type: :time, value: "00:00:00"},
               %Xler{type: :datetime, value: "2024-03-01T00:00:00"},
               %Xler{type: :duration, value: "PT36H"},
               %Xler{type: :string, value: "45351"}
             ] = second

      assert %Xler{type: :duration, value: "PT5M3.025S"} = Enum.at(third, 3)

      assert {:ok,
              [["2024-02-29", "12:30:45.125", "2024-02-29T12:30:45.125", "45351", "0.5"] | _]} =
               Xler.parse(path, "Sheet", typed: false)
    end
  end

  test "formats calculated results and preserves formula text and cached values on request" do
    path = file("dates.xlsx")

    assert {:ok,
            [
              [
                %Xler{type: :date, value: "2024-02-29"},
                %Xler{type: :date, value: "2024-03-01", format: %{number_format: "yyyy-mm-dd"}},
                %Xler{type: :datetime, value: "2024-02-29T12:00:00"},
                %Xler{type: :integer, value: 90702}
              ]
            ]} = Xler.parse(path, "Calculated")

    assert {:ok,
            [
              [
                _,
                %Xler{type: :formula, value: "=A1+1", format: %{number_format: "yyyy-mm-dd"}},
                _,
                _
              ]
            ]} =
             Xler.parse(path, "Calculated", formulas: :formula)

    assert {:ok, [[%Xler{type: :integer, value: 99}]]} =
             Xler.parse(file("formulas.xlsx"), "Other data", formulas: :cached, typed: true)

    assert {:ok, [["99"]]} =
             Xler.parse(file("formulas.xlsx"), "Other data", formulas: :cached, typed: false)
  end

  test "reads Excel format codes only where the public reader exposes them" do
    for ext <- ~w(xlsx xlsm xlam) do
      assert {:ok, [row | _]} = Xler.parse(file("formats." <> ext), "Dates & times")

      assert [
               %Xler{value: "2024-02-29", type: :date, format: %{number_format: "yyyy-mm-dd"}},
               %Xler{
                 value: "2024-02-29T00:00:00",
                 type: :datetime,
                 format: %{number_format: "yyyy-mm-dd hh:mm:ss"}
               },
               %Xler{value: "12:00:00", type: :time, format: %{number_format: "hh:mm:ss"}},
               %Xler{value: "PT12H", type: :duration, format: %{number_format: "[h]:mm:ss"}},
               %Xler{value: 45351, type: :integer, format: nil}
             ] = row
    end

    for ext <- ~w(xls xla xlsb) do
      assert {:ok, [row | _]} = Xler.parse(file("formats." <> ext), "Dates & times")
      assert Enum.all?(row, &is_nil(&1.format))
      assert Enum.map(row, & &1.type) == [:date, :date, :time, :duration, :integer]
      assert Enum.map(row, & &1.value) == ["2024-02-29", "2024-02-29", "12:00:00", "PT12H", 45351]
    end
  end

  test "preserves ODS ISO values and does not infer a clock format from elapsed hours" do
    assert {:ok,
            [
              [
                %Xler{type: :date, value: "2024-02-29", format: nil},
                %Xler{type: :datetime, value: "2024-02-29T00:00:00", format: nil},
                %Xler{type: :duration, value: "PT12H30M45S", format: nil},
                %Xler{type: :duration, value: "PT36H", format: nil},
                %Xler{type: :integer, value: 45351, format: nil}
              ]
            ]} = Xler.parse(file("dates.ods"), "Dates")
  end

  test "does not invent formatting for unsupported styles" do
    assert {:ok,
            [
              [
                %Xler{type: :integer, value: 2, format: nil},
                %Xler{type: :formula, value: "of:=SUM([.A1:.A2])", format: nil},
                _
              ]
              | _
            ]} =
             Xler.parse(file("formulas.ods"), "Totals", formulas: :formula)
  end

  test "rejects invalid and duplicate options" do
    for options <- [[typed: :yes], [typed: true, typed: false], [unknown: true], [:typed]] do
      assert {:error, _} = Xler.parse(file("cell_types.xlsx"), "Types", options)
    end
  end
end
