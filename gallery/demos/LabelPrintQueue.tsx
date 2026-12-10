import { View } from "nsh";
import { LabelPrintQueue } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0738 LabelPrintQueue: labels waiting to print as a table, the printer's lamp and name, a switch to pause the queue, and a picked job printed again. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabelPrintQueue rows={sample.print_jobs} printer={sample.printer} connected={true} />
      <LabelPrintQueue rows={sample.print_jobs} printer={sample.printer} connected={false} variant="ledger" />
    </View>
  );
}
