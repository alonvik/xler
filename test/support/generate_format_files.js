// Run with SheetJS (xlsx 0.18.5) on NODE_PATH.
const XLSX = require("xlsx");
const path = require("path");
const wb = XLSX.utils.book_new();
XLSX.utils.book_append_sheet(wb, XLSX.utils.aoa_to_sheet([[1]]), "Other");
const sheet = XLSX.utils.aoa_to_sheet([
  [], [null, 45351, 45351, 0.5, 0.5, 45351],
  [null, 45351.5, 45351.5, 1.5, 1.5, 0.5],
]);
for (const row of [2, 3]) {
  sheet["B" + row].z = "yyyy-mm-dd";
  sheet["C" + row].z = "yyyy-mm-dd hh:mm:ss";
  sheet["D" + row].z = "hh:mm:ss";
  sheet["E" + row].z = "[h]:mm:ss";
}
XLSX.utils.book_append_sheet(wb, sheet, "Dates & times");
for (const bookType of ["xls", "xla", "xlsb", "xlsx", "xlsm", "xlam"]) {
  XLSX.writeFile(wb, path.join(__dirname, "../data/formats." + bookType), {bookType});
}
