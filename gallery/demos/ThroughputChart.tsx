import { View } from "nsh";
import { ThroughputChart } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0807 ThroughputChart: units moved per hour across the day by shift as bars, with the peak hour and its rate as a figure. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThroughputChart hours={sample.hours} shifts={sample.shifts} units={sample.throughput} />
      <ThroughputChart hours={sample.hours} shifts={sample.shifts} units={sample.throughput} variant="stacked" />
    </View>
  );
}
