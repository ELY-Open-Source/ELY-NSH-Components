import { View } from "nsh";
import { EndOfDaySummary } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0797 EndOfDaySummary: the day closed out: delivered, failed, kilometres and hours as readings, the outcomes as a donut, parcels going back to the depot listed, the shift ended by holding. */
export function Demo() {
  return (
    <View class="gap-6">
      <EndOfDaySummary values={sample.day_values} outcomes={[31, 4, 3, 4]} returns={sample.waybills.slice(0, 2)} />
      <EndOfDaySummary values={sample.day_values} outcomes={[31, 4, 3, 4]} returns={[]} variant="pie" />
    </View>
  );
}
