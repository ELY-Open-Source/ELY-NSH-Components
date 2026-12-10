import { View } from "nsh";
import { TransferReceipt } from "ely/banking";
import { sample } from "../samples/banking";

/** 0498 TransferReceipt: the receipt once money has left: a stamped card with the amount, the reference as a barcode, its terms, shared or closed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferReceipt amount={sample.review_amount} reference={sample.reference} terms={sample.receipt_terms} />
      <TransferReceipt amount={sample.review_amount} reference={sample.reference} terms={sample.receipt_terms} variant="ink" />
    </View>
  );
}
