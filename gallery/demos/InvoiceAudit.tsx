import { View } from "nsh";
import { InvoiceAudit } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0803 InvoiceAudit: an invoice checked against the contract: billed and contracted per charge with the difference, the overcharge totalled and called out, approved or disputed. */
export function Demo() {
  return (
    <View class="gap-6">
      <InvoiceAudit invoice={sample.invoice} charges={sample.charges} billed={[820, 124, 60, 45]} contracted={[820, 96, 60, 0]} currency="EUR" />
      <InvoiceAudit invoice={sample.invoice} charges={sample.charges} billed={[820, 96, 60, 0]} contracted={[820, 96, 60, 0]} currency="EUR" variant="primary" />
    </View>
  );
}
