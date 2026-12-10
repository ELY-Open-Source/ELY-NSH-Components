import { View } from "nsh";
import { TopEntitiesTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1071 TopEntitiesTable: the leaders by one figure: ranked rows with each value and its share of the whole, cut to the top five, ten or all from a menu, and the same leaders as bars, on a panel headed by the total. */
export function Demo() {
  return (
    <View class="gap-6">
      <TopEntitiesTable names={sample.accounts} values={sample.account_values} unit="USD" />
      <TopEntitiesTable names={sample.accounts} values={sample.account_values} unit="USD" variant="ledger" />
    </View>
  );
}
