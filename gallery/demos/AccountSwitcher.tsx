import { View } from "nsh";
import { AccountSwitcher } from "ely/banking";
import { sample } from "../samples/banking";

/** 0485 AccountSwitcher: the current account on a key; the key opens a card listing every account with its balance to switch to. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountSwitcher names={sample.account_names} balances={sample.account_balances} />
      <AccountSwitcher names={sample.account_names} balances={sample.account_balances} value={1} variant="ink" />
    </View>
  );
}
