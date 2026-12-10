import { View } from "nsh";
import { TransitMap } from "ely/travel";
import { sample } from "../samples/travel";

/** 1752 TransitMap: a line drawn as its stations on a ticked track, the train's station filled, with tabs to switch line. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransitMap lines={sample.map_lines} stations={sample.map_stations} value={2} />
      <TransitMap lines={sample.map_lines} line={1} stations={sample.map_stations} value={4} variant="numbered" />
    </View>
  );
}
