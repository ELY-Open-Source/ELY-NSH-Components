import { View } from "nsh";
import { InvoiceTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1110 InvoiceTable: past and open invoices: the amount still owed on top, a status filter, and a table of number, date, amount and status; choosing a row downloads it. */
export function Demo() {
  return (
    <View class="gap-6">
      <InvoiceTable numbers={sample.invoice_numbers} dates={sample.invoice_dates} amounts={sample.invoice_amounts} statuses={sample.invoice_statuses} currency="USD" />
      <InvoiceTable numbers={sample.invoice_numbers} dates={sample.invoice_dates} amounts={sample.invoice_amounts} statuses={sample.invoice_statuses} currency="USD" variant="ledger" />
    </View>
  );
}
