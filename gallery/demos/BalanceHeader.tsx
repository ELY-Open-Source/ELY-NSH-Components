import { View } from "nsh";
import { BalanceHeader } from "ely/banking";
import { sample } from "../samples/banking";

/** 0475 BalanceHeader: the account's balance as a large figure that hides behind a mask on a press, what is available to spend under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BalanceHeader account={sample.account_name} balance={8421.37} available={7980.12} currency="USD" />
      <BalanceHeader account={sample.account_name} balance={8421.37} available={7980.12} currency="USD" variant="ink" size="large" />
    </View>
  );
}
