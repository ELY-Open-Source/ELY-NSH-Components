import { View } from "nsh";
import { TripPlannerEnergy } from "ely/car";
import { sample } from "../samples/car";

/** 1705 TripPlannerEnergy: a long trip's energy: the charge on arrival, the charging stops and the total time in a strip, then each leg with the charge it ends on. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripPlannerEnergy figures={sample.plan_figures} legs={sample.plan_legs} ends={sample.plan_ends} />
      <TripPlannerEnergy figures={sample.plan_figures} legs={sample.plan_legs} ends={sample.plan_ends} variant="index" />
    </View>
  );
}
