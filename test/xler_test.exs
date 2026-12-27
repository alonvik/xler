defmodule XlerTest do
  use ExUnit.Case
  # doctest Xler

  def file(), do: File.cwd!() <> "/test/data/sample.xlsx"

  # Helper function for test data files
  defp test_file(name), do: Path.join([File.cwd!(), "test", "data", name])

  describe "formulas" do
    test "calculates uncached formulas and cross-sheet dependencies by default" do
      path = test_file("formulas.xlsx")
      expected = {:ok, [["5", "2", "20"], ["", "3", "yes"]]}
      assert Xler.parse(path, "Totals", typed: false) == expected
      assert Xler.parse(path, "Totals", typed: false, formulas: :calculate) == expected
      assert Xler.parse(path, "Other data", typed: false) == {:ok, [["4"]]}
      assert Xler.parse(path, "Errors", typed: false) == {:ok, [["#DIV/0!"]]}
    end

    test "returns formulas in their original positions alongside ordinary cells" do
      assert Xler.parse(test_file("formulas.xlsx"), "Totals", typed: false, formulas: :formula) ==
               {:ok,
                [
                  ["=SUM(C2:C3)", "2", "=B2*'Other data'!A1"],
                  ["", "3", ~s|=IF(D2>5,"yes","no")|]
                ]}
    end

    test "cached mode reads only saved values" do
      path = test_file("formulas.xlsx")
      assert Xler.parse(path, "Totals", typed: false, formulas: :cached) == {:ok, [["2"], ["3"]]}
      assert Xler.parse(path, "Other data", typed: false, formulas: :cached) == {:ok, [["99"]]}
      assert Xler.parse(path, "Other data", typed: false, formulas: :formula) == {:ok, [["=2+2"]]}
    end

    test "rejects invalid formula options" do
      assert {:error, _} = Xler.parse(file(), "Sheet1", formulas: :unknown)
      assert {:error, _} = Xler.parse(file(), "Sheet1", nil)
    end
  end

  describe "OpenDocument formulas" do
    test "evaluates ranges, dependent formulas and references to other sheets" do
      path = test_file("formulas.ods")
      assert Xler.worksheets(path) == {:ok, ["Totals", "Other data"]}
      expected = {:ok, [["2", "5", "20"], ["3", "yes;[.A1]", "#DIV/0!"]]}
      assert Xler.parse(path, "Totals", typed: false) == expected
      assert Xler.parse(path, "Totals", typed: false, formulas: :calculate) == expected
      assert Xler.parse(path, "Other data", typed: false) == {:ok, [["4"]]}
    end

    test "returns original OpenFormula text without translating references or separators" do
      assert Xler.parse(test_file("formulas.ods"), "Totals", typed: false, formulas: :formula) ==
               {:ok,
                [
                  ["2", "of:=SUM([.A1:.A2])", "of:=[.$B$1]*[$'Other data'.A1]"],
                  ["3", ~s|of:=IF([.C1]>5;"yes;[.A1]";"no")|, "of:=1/0"]
                ]}
    end

    test "cached mode preserves stale ODS results and omits uncached cells" do
      assert Xler.parse(test_file("formulas.ods"), "Totals", typed: false, formulas: :cached) ==
               {:ok, [["2", "99"], ["3", ""]]}
    end
  end

  describe "happy path" do
    test "can read worksheets from xlsx file" do
      assert Xler.worksheets(file()) == {:ok, ["Sheet1"]}
    end

    test "gets a list of data returned via the worksheet name" do
      {:ok, data} = Xler.parse(file(), "Sheet1")

      assert length(data) == 701
    end

    test "returns the correct first row" do
      {:ok, data} = Xler.parse(file(), "Sheet1")

      assert data |> List.first() |> Enum.map(& &1.value) == [
               "Segment",
               "Country",
               "Product",
               "Discount Band",
               "Units Sold",
               "Manufacturing Price",
               "Sale Price",
               "Gross Sales",
               "Discounts",
               " Sales",
               "COGS",
               "Profit",
               "Date",
               "Month Number",
               "Month Name",
               "Year"
             ]
    end

    test "returns worksheet names in workbook order on repeated reads" do
      path = test_file("multiple_sheets.xlsx")

      for _ <- 1..5 do
        assert {:ok, ["Sheet1", "Data", "Summary"]} = Xler.worksheets(path)
      end
    end

    test "can parse empty worksheet" do
      assert {:ok, data} = Xler.worksheets(test_file("empty_sheet.xlsx"))
      assert data == ["Sheet1"]
    end

    test "can parse single cell" do
      assert {:ok, data} = Xler.parse(test_file("single_cell.xlsx"), "Sheet1")
      assert [[%Xler{value: "test", type: :string, format: nil}]] = data
    end

    test "can parse unicode content" do
      assert {:ok, data} = Xler.parse(test_file("unicode_data.xlsx"), "Sheet1")
      assert length(data) > 0
      # Verify Unicode is preserved in the data
      assert Enum.any?(data, fn row ->
               Enum.any?(row, &(&1.type == :string and String.contains?(&1.value, "日本語")))
             end)
    end
  end

  describe "worksheets/1 error handling" do
    test "returns error for nil input" do
      assert {:error, _} = Xler.worksheets(nil)
    end

    test "returns error for integer input" do
      assert {:error, _} = Xler.worksheets(12345)
    end

    test "returns error for atom input" do
      assert {:error, _} = Xler.worksheets(:some_atom)
    end

    test "returns error for list input" do
      assert {:error, _} = Xler.worksheets([1, 2, 3])
    end

    test "returns error for map input" do
      assert {:error, _} = Xler.worksheets(%{key: "value"})
    end

    test "returns error for non-existent file" do
      assert {:error, msg} = Xler.worksheets(test_file("nonexistent.xlsx"))
      assert is_binary(msg)
    end

    test "returns error for empty string filename" do
      assert {:error, msg} = Xler.worksheets("")
      assert is_binary(msg)
    end

    test "returns error for non-Excel file (text file)" do
      assert {:error, msg} = Xler.worksheets(test_file("invalid.txt"))
      assert is_binary(msg)
    end
  end

  describe "parse/2 error handling" do
    test "returns error for nil filename" do
      assert {:error, _} = Xler.parse(nil, "Sheet1")
    end

    test "returns error for integer filename" do
      assert {:error, _} = Xler.parse(12345, "Sheet1")
    end

    test "returns error for non-string filename" do
      assert {:error, _} = Xler.parse(:atom, "Sheet1")
    end

    test "returns error for non-existent file" do
      assert {:error, msg} = Xler.parse(test_file("nonexistent.xlsx"), "Sheet1")
      assert is_binary(msg)
    end

    test "returns error for nil worksheet name" do
      assert {:error, _} = Xler.parse(file(), nil)
    end

    test "returns error for integer worksheet name" do
      assert {:error, _} = Xler.parse(file(), 123)
    end

    test "returns error for non-string worksheet name" do
      assert {:error, _} = Xler.parse(file(), :atom)
    end

    test "returns error for empty worksheet name" do
      assert {:error, msg} = Xler.parse(file(), "")
      assert is_binary(msg)
    end

    test "returns error for worksheet that doesn't exist in file" do
      assert {:error, msg} = Xler.parse(file(), "NonExistentSheet")
      assert is_binary(msg)
    end

    test "returns error for non-Excel file" do
      assert {:error, msg} = Xler.parse(test_file("invalid.txt"), "Sheet1")
      assert is_binary(msg)
    end
  end

  describe "multiple worksheets" do
    test "can parse each worksheet from multi-sheet file individually" do
      {:ok, data1} = Xler.parse(test_file("multiple_sheets.xlsx"), "Sheet1")
      {:ok, data2} = Xler.parse(test_file("multiple_sheets.xlsx"), "Data")
      {:ok, data3} = Xler.parse(test_file("multiple_sheets.xlsx"), "Summary")

      assert length(data1) > 0
      assert length(data2) > 0
      assert length(data3) > 0
    end
  end

  describe "special characters" do
    test "can read worksheet with special characters in sheet name" do
      assert {:ok, sheets} = Xler.worksheets(test_file("special_chars.xlsx"))
      assert "Data & Stats" in sheets
    end

    test "can parse worksheet with special characters in sheet name" do
      assert {:ok, data} = Xler.parse(test_file("special_chars.xlsx"), "Data & Stats")
      assert length(data) > 0
    end
  end
end
