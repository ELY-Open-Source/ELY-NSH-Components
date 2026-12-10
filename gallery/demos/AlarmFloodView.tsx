import { View } from "nsh";
import { AlarmFloodView } from "ely/industry";
import { sample } from "../samples/industry";

/** 2266 AlarmFloodView: an alarm flood: alarms per ten minutes as bars against the flood threshold, a lamp while in flood, and the tags raising the most. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmFloodView ticks={sample.slots} rates={[3, 5, 4, 18, 26, 14]} threshold={10} sources={sample.flood_sources} counts={sample.flood_counts} />
      <AlarmFloodView ticks={sample.slots} rates={[2, 3, 4, 3, 5, 4]} threshold={10} sources={sample.flood_sources} counts={sample.flood_counts} variant="grouped" />
    </View>
  );
}
