import { View } from "nsh";
import { DayPlan } from "ely/travel";
import { sample } from "../samples/travel";

/** 1826 DayPlan: one day of the trip: the date as a title, the plans as blocks on an hour grid, and the day's walking and spend in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <DayPlan date={sample.day_title} start={sample.day_start} events={sample.day_events} figures={sample.day_figures} />
      <DayPlan date={sample.day_title} start={sample.day_start} events={sample.day_events} figures={sample.day_figures} variant="week" />
    </View>
  );
}
