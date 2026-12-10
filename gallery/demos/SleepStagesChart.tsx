import { View } from "nsh";
import { SleepStagesChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0914 SleepStagesChart: sleep by stage: each night's minutes awake, in REM, light and deep sleep as bars, and last night's split as a donut with the total. */
export function Demo() {
  return (
    <View class="gap-6">
      <SleepStagesChart night={sample.sleep_night} nights={sample.week_days} stages={sample.sleep_stages} />
      <SleepStagesChart night={sample.sleep_night} nights={sample.week_days} stages={sample.sleep_stages} variant="grouped" />
    </View>
  );
}
