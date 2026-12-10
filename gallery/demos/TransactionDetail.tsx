import { View } from "nsh";
import { TransactionDetail } from "ely/banking";
import { sample } from "../samples/banking";

/** 0478 TransactionDetail: one transaction: the merchant's mark and the signed amount, its terms listed, the reference copyable, split or dispute one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransactionDetail merchant={sample.detail_merchant} amount={-42.18} currency="USD" terms={sample.detail_terms} />
      <TransactionDetail merchant={sample.detail_merchant} amount={-42.18} currency="USD" terms={sample.detail_terms} variant="ink" />
    </View>
  );
}
