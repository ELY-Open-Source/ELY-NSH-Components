import { View } from "nsh";
import { PassPlans } from "ely/travel";
import { sample } from "../samples/travel";

/** 1783 PassPlans: ride passes side by side: each plan's price, rides and minutes in rows, the best value tagged, and the plan picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <PassPlans plans={sample.pass_plans} values={sample.pass_values} pick={1} />
      <PassPlans plans={sample.pass_plans} values={sample.pass_values} pick={2} variant="columns" />
    </View>
  );
}
