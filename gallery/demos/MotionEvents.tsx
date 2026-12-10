import { View } from "nsh";
import { MotionEvents } from "ely/home";
import { sample } from "../samples/home";

/** 1541 MotionEvents: the snapshots motion took today, each with its time, and keys to show only people, vehicles or animals. */
export function Demo() {
  return (
    <View class="gap-6">
      <MotionEvents images={sample.snapshots} times={sample.snapshot_times} />
      <MotionEvents images={sample.snapshots} times={sample.snapshot_times} variant="strip" />
    </View>
  );
}
