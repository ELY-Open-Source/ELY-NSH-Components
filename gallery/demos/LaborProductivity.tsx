import { View } from "nsh";
import { LaborProductivity } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0808 LaborProductivity: units per hour per zone as box plots of every worker's rate, and the top workers in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <LaborProductivity zones={sample.zones} rates={sample.zone_rates} rows={sample.top_workers} />
      <LaborProductivity zones={sample.zones} rates={sample.zone_rates} rows={sample.top_workers} variant="points" />
    </View>
  );
}
