import { View } from "nsh";
import { FreightInvoiceTable } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0802 FreightInvoiceTable: carrier invoices a page at a time: invoice, carrier, amount, due and status, the total of the page shown, a row opening the invoice. */
export function Demo() {
  return (
    <View class="gap-6">
      <FreightInvoiceTable rows={sample.invoices} amounts={sample.invoice_amounts} currency="EUR" />
      <FreightInvoiceTable rows={sample.invoices} amounts={sample.invoice_amounts} currency="EUR" variant="striped" />
    </View>
  );
}
