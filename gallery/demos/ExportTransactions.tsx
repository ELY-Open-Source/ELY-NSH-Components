import { View } from "nsh";
import { ExportTransactions } from "ely/banking";

/** 0493 ExportTransactions: exporting transactions: a date range, a file format and whether pending ones count, sent as one request. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExportTransactions />
      <ExportTransactions variant="bare" size="small" />
    </View>
  );
}
