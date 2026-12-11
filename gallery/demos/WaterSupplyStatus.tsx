import { View } from "nsh";
import { WaterSupplyStatus } from "ely/gov";
import { sample } from "../samples/gov";

/** 2508 WaterSupplyStatus: the water supply: the reservoir level on a lamp bar, each area's supply state and pressure, and planned interruptions with their dates. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaterSupplyStatus reservoir={0.72} rows={sample.water_rows} planned={sample.water_works} dates={sample.water_dates} />
      <WaterSupplyStatus reservoir={0.38} rows={sample.water_rows} planned={sample.water_works} dates={sample.water_dates} variant="dot" />
    </View>
  );
}
