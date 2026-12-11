import { View } from "nsh";
import { PipelineMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2399 PipelineMap: a pipeline end to end: each segment laid out at its length, and each station with its pressure. */
export function Demo() {
  return (
    <View class="gap-6">
      <PipelineMap segments={sample.segments} lengths={[84, 132, 61, 97]} stations={sample.stations} pressures={sample.station_pressures} />
      <PipelineMap segments={sample.segments} lengths={[84, 132, 61, 97]} stations={sample.stations} pressures={sample.station_pressures} variant="ink" />
    </View>
  );
}
