import { View } from "nsh";
import { ReconciliationTable } from "ely/banking";
import { sample } from "../samples/banking";

/** 0544 ReconciliationTable: the books against the bank: rows filtered by matched, unmatched or partial, the difference left in a window, matching run with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReconciliationTable rows={sample.reconciliation} difference="-212.40" />
      <ReconciliationTable rows={sample.reconciliation} difference="-212.40" variant="outline" />
    </View>
  );
}
