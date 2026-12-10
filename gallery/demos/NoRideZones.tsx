import { View } from "nsh";
import { NoRideZones } from "ely/travel";
import { sample } from "../samples/travel";

/** 1774 NoRideZones: where riding stops or slows: each area with its rule on a badge, and the speed allowed in slow areas on a needle gauge. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoRideZones areas={sample.restricted_areas} rules={sample.restricted_rules} limit={8} />
      <NoRideZones areas={sample.restricted_areas} rules={sample.restricted_rules} limit={12} variant="ink" />
    </View>
  );
}
