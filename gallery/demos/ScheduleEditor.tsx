import { View } from "nsh";
import { ScheduleEditor } from "ely/home";
import { sample } from "../samples/home";

/** 1581 ScheduleEditor: when an automation runs: the time, and the days of the week as chips. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduleEditor at="07:00" days={sample.weekdays_chosen} />
      <ScheduleEditor at="21:30" days={sample.weekdays_chosen} variant="accent" />
    </View>
  );
}
