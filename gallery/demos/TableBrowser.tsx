import { View } from "nsh";
import { TableBrowser } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1226 TableBrowser: browsing a database: its tables with row counts down the side, and the chosen table's rows to edit in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <TableBrowser tables={sample.db_tables} counts={sample.table_counts} columns={sample.result_columns} rows={sample.result_rows} />
      <TableBrowser tables={sample.db_tables} counts={sample.table_counts} columns={sample.result_columns} rows={sample.result_rows} variant="sheet" />
    </View>
  );
}
