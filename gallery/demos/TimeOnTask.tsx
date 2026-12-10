import { View } from "nsh";
import { TimeOnTask } from "ely/education";
import { sample } from "../samples/education";

/** 1032 TimeOnTask: where study time went: total, daily average and longest focus as figures, minutes each day split by subject as stacked bars, and the share by subject as a ring. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeOnTask values={sample.time_values} days={sample.week_days} subjects={sample.subjects} minutes={sample.time_minutes} />
      <TimeOnTask values={sample.time_values} days={sample.week_days} subjects={sample.subjects} minutes={sample.time_minutes} variant="grouped" />
    </View>
  );
}
