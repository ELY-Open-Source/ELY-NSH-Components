import { View } from "nsh";
import { CapacityPlanner } from "ely/industry";
import { sample } from "../samples/industry";

/** 2239 CapacityPlanner: load against capacity: hours booked per week stacked by line, the capacity line, the overtime to add on a slider, and the weeks still over. */
export function Demo() {
  return (
    <View class="gap-6">
      <CapacityPlanner weeks={sample.weeks} lines={sample.lines} loads={[[96, 104, 112, 88, 120, 92], [40, 48, 44, 52, 50, 46], [60, 72, 64, 70, 66, 58]]} capacity={200} />
      <CapacityPlanner weeks={sample.weeks} lines={sample.lines} loads={[[80, 92, 100, 96, 90, 84], [36, 40, 44, 42, 40, 38], [54, 60, 58, 62, 64, 56]]} capacity={200} variant="grouped" />
    </View>
  );
}
