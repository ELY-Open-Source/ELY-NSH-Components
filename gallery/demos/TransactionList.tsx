import { View } from "nsh";
import { TransactionList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0477 TransactionList: transactions under sticky day headers, narrowed by a search on the merchant as it is typed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransactionList rows={sample.transactions} />
      <TransactionList rows={sample.transactions} variant="rule" />
    </View>
  );
}
