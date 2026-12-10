import { View } from "nsh";
import { EmissionsMonitor } from "ely/industry";
import { sample } from "../samples/industry";

/** 2285 EmissionsMonitor: the stack emissions monitor: a pollutant over the day against its permit limit, the share of the year's permit used, and a warning when a reading crosses the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmissionsMonitor pollutant="NOx" ticks={sample.hours} values={[72, 78, 81, 76, 70, 74]} limit={100} used={46} />
      <EmissionsMonitor pollutant="SO2" ticks={sample.hours} values={[40, 52, 61, 118, 66, 48]} limit={100} used={71} variant="area" />
    </View>
  );
}
