import { View } from "nsh";
import { DrillSchedule } from "ely/gov";
import { sample } from "../samples/gov";

/** 2467 DrillSchedule: the drill schedule: planned drills by day with their time and place, and a key to plan another. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrillSchedule drills={sample.drills} />
      <DrillSchedule drills={sample.drills} variant="compact" />
    </View>
  );
}
