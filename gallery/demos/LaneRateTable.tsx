import { View } from "nsh";
import { LaneRateTable } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0775 LaneRateTable: contracted rates per lane in an editable sheet of origin, destination, mode, rate and valid-to, narrowed by a search; each edit reported. */
export function Demo() {
  return (
    <View class="gap-6">
      <LaneRateTable rows={sample.lane_rates} />
      <LaneRateTable rows={sample.lane_rates} variant="ledger" />
    </View>
  );
}
