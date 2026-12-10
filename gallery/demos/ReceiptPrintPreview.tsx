import { View } from "nsh";
import { ReceiptPrintPreview } from "ely/banking";
import { sample } from "../samples/banking";

/** 0548 ReceiptPrintPreview: a till receipt as it will print: the shop's stamp, the items and total in a bracketed frame, a dotted tear line and the barcode, then print. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReceiptPrintPreview shop={sample.merchant} items={sample.receipt_items} total="$18.40" code="R-204118" />
      <ReceiptPrintPreview shop={sample.merchant} items={sample.receipt_items} total="$18.40" code="R-204118" variant="ruler" />
    </View>
  );
}
