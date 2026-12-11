import { View } from "nsh";
import { KpiTicker } from "ely/gov";

/** 2434 KpiTicker: a scrolling ticker of city readings on a dot matrix: one reading at a time with its change, and lamps for which reading is up. */
export function Demo() {
  return (
    <View class="gap-6">
      <KpiTicker lines={["AQI 42 -3", "BUS ON TIME 96% +1", "CASES OPEN 128 +6", "POWER 3.2 GW"]} value={0} />
      <KpiTicker lines={["AQI 42 -3", "BUS ON TIME 96% +1", "CASES OPEN 128 +6", "POWER 3.2 GW"]} value={2} variant="paper" />
    </View>
  );
}
