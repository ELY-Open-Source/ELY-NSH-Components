import { View } from "nsh";
import { QueryResultGrid } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1225 QueryResultGrid: the rows a query returned: how many and how fast, a key to copy them as CSV, the rows a page at a time, and the pages. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueryResultGrid columns={sample.result_columns} rows={sample.result_rows} millis={18} />
      <QueryResultGrid columns={sample.result_columns} rows={sample.result_rows} millis={18} variant="ledger" />
    </View>
  );
}
