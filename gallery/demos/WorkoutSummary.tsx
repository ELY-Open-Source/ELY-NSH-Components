import { View } from "nsh";
import { WorkoutSummary } from "ely/medical";
import { sample } from "../samples/medical";

/** 0921 WorkoutSummary: a finished workout: its kind, duration, distance, energy and average heart rate on a strip, pace per split as bars, heart rate across it as a line, and a key to share. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkoutSummary kind={sample.workout_kind} stats={sample.workout_stats} splits={sample.workout_splits} pace={sample.workout_pace} hr={sample.workout_hr} />
      <WorkoutSummary kind={sample.workout_kind} stats={sample.workout_stats} splits={sample.workout_splits} pace={sample.workout_pace} hr={sample.workout_hr} variant="ink" />
    </View>
  );
}
