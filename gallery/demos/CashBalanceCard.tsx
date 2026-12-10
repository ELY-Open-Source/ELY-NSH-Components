import { View } from "nsh";
import { CashBalanceCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0407 CashBalanceCard: cash by currency: the settled balance large, unsettled and withdrawable below, deposit and withdraw one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <CashBalanceCard currencies={sample.currencies} balances={[[12400.5, 1830, 10570.5], [3200, 0, 3200], [88000, 12000, 76000]]} />
      <CashBalanceCard currencies={sample.currencies} balances={[[12400.5, 1830, 10570.5], [3200, 0, 3200], [88000, 12000, 76000]]} value={2} variant="rail" />
    </View>
  );
}
