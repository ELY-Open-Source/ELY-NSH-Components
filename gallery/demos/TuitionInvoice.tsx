import { View } from "nsh";
import { TuitionInvoice } from "ely/education";
import { sample } from "../samples/education";

/** 1010 TuitionInvoice: a term's fees: who and which term it is for and its number, each charge and discount, the balance, the plan's instalments on a step line, and keys to pay or download. */
export function Demo() {
  return (
    <View class="gap-6">
      <TuitionInvoice facts={sample.invoice_facts} rows={sample.invoice_rows} balance={sample.invoice_balance} instalments={sample.instalments} paid={1} />
      <TuitionInvoice facts={sample.invoice_facts} rows={sample.invoice_rows} balance={sample.invoice_balance} instalments={sample.instalments} paid={0} variant="ink" />
    </View>
  );
}
