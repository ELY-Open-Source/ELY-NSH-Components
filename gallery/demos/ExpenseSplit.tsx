import { View } from "nsh";
import { ExpenseSplit } from "ely/travel";
import { sample } from "../samples/travel";

/** 1829 ExpenseSplit: sharing the trip's costs: what each person paid as bars, what each owes or is owed in a ledger, and a key to settle up. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExpenseSplit people={sample.split_people} paid={sample.split_paid} />
      <ExpenseSplit people={sample.split_people} paid={sample.split_paid} variant="stacked" />
    </View>
  );
}
