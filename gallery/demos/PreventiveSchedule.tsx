import { View } from "nsh";
import { PreventiveSchedule } from "ely/industry";
import { sample } from "../samples/industry";

/** 2209 PreventiveSchedule: planned maintenance on a timeline: each task as a bar from its start for its length in days, and today marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <PreventiveSchedule tasks={sample.pm_tasks} starts={[1, 3, 6, 9, 14, 20]} days={[1, 2, 1, 3, 2, 1]} today={4} />
      <PreventiveSchedule tasks={sample.pm_tasks} starts={[0, 2, 5, 8, 12, 18]} days={[2, 1, 1, 2, 3, 1]} today={7} variant="ruled" />
    </View>
  );
}
