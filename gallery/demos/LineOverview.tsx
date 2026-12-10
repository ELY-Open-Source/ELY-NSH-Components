import { View } from "nsh";
import { LineOverview } from "ely/industry";
import { sample } from "../samples/industry";

/** 2196 LineOverview: a production line at a glance: its name and shift, the line's output, OEE and rate, and each station with its state to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <LineOverview name="Line 3 Body" shift={sample.shift} figures={sample.line_figures} stations={sample.stations} states={sample.station_states} />
      <LineOverview name="Line 1 Paint" shift={sample.shift} figures={sample.line_figures} stations={sample.stations} states={sample.station_states} variant="index" />
    </View>
  );
}
