import { View } from "nsh";
import { FollowUpScheduler } from "ely/medical";
import { sample } from "../samples/medical";

/** 0854 FollowUpScheduler: booking a follow-up: how soon, as one week to three months, the clinician's week with the open times, and a key to book the one picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <FollowUpScheduler start={sample.week_start} open={sample.open_times} />
      <FollowUpScheduler start={sample.week_start} open={sample.open_times} variant="day" />
    </View>
  );
}
