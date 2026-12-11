import { View } from "nsh";
import { ScheduleTrigger } from "ely/ai";
import { sample } from "../samples/ai";

/** 2615 ScheduleTrigger: running a workflow on a schedule: how often, the time of day, the weekdays, and the next runs it will make. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduleTrigger time="09:00" days={sample.trigger_days} next={sample.trigger_runs} />
      <ScheduleTrigger time="18:30" days={sample.trigger_days} next={sample.trigger_runs} variant="period" />
    </View>
  );
}
