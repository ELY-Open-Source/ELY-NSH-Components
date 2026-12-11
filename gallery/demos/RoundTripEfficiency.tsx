import { View } from "nsh";
import { RoundTripEfficiency } from "ely/energy";
import { sample } from "../samples/energy";

/** 2351 RoundTripEfficiency: round-trip efficiency: this month's figure and its change, and the spread of daily efficiency month by month. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoundTripEfficiency efficiency={87.4} months={sample.months} daily={sample.rte_daily} />
      <RoundTripEfficiency efficiency={85.9} months={sample.months} daily={sample.rte_daily} variant="points" />
    </View>
  );
}
