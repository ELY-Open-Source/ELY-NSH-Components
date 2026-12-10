import { View } from "nsh";
import { KpiWallboard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0814 KpiWallboard: the operation's numbers for a wall screen: a running clock, a grid of figures each with change and trend, and a status bar along the foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <KpiWallboard names={sample.kpi_names} values={sample.kpi_values} deltas={sample.kpi_deltas} trends={sample.kpi_trends} status={sample.wall_status} time={36000} />
      <KpiWallboard names={sample.kpi_names} values={sample.kpi_values} deltas={sample.kpi_deltas} trends={sample.kpi_trends} status={sample.wall_status} time={36000} variant="ink" />
    </View>
  );
}
