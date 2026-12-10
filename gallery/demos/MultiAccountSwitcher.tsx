import { View } from "nsh";
import { MultiAccountSwitcher } from "ely/finance";
import { sample } from "../samples/finance";

/** 0413 MultiAccountSwitcher: accounts in a menu with their type and value, the current one on the trigger; switching slides the figures over. */
export function Demo() {
  return (
    <View class="gap-6">
      <MultiAccountSwitcher accounts={sample.accounts} kinds={sample.account_kinds} values={sample.account_values} />
      <MultiAccountSwitcher accounts={sample.accounts} kinds={sample.account_kinds} values={sample.account_values} value={1} variant="quiet" size="small" />
    </View>
  );
}
