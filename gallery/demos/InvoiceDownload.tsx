import { View } from "nsh";
import { InvoiceDownload } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0655 InvoiceDownload: an order's invoices as a file list, downloaded as PDF or CSV picked on a segment. */
export function Demo() {
  return (
    <View class="gap-6">
      <InvoiceDownload files={sample.invoices} sizes={[48210, 51904]} dates={sample.invoice_dates} />
      <InvoiceDownload files={sample.invoices} sizes={[48210, 51904]} dates={sample.invoice_dates} variant="compact" />
    </View>
  );
}
