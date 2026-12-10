import { View } from "nsh";
import { RideCostMeter } from "ely/travel";

/** 1771 RideCostMeter: what the ride costs so far: the amount on a readout, the unlock fee, the minute rate and the daily cap, and a ring of how close the cap is. */
export function Demo() {
  return (
    <View class="gap-6">
      <RideCostMeter minutes={14} unlock={1} perMinute={0.22} cap={15} />
      <RideCostMeter minutes={52} unlock={1} perMinute={0.22} cap={15} variant="frame" />
    </View>
  );
}
