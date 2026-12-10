import { View } from "nsh";
import { ChargingCurve } from "ely/car";
import { sample } from "../samples/car";

/** 1694 ChargingCurve: the charging power against the charge so far, with the peak, average and energy added beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargingCurve power={sample.curve_power} ticks={sample.curve_ticks} details={sample.curve_details} />
      <ChargingCurve power={sample.curve_power} ticks={sample.curve_ticks} details={sample.curve_details} variant="area" />
    </View>
  );
}
