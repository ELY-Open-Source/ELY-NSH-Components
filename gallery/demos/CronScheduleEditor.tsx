import { View } from "nsh";
import { CronScheduleEditor } from "ely/devtools";

/** 1194 CronScheduleEditor: when a job runs on a timer: presets for common schedules, wheels for minute, hour, day, month and weekday, and the cron line they make. */
export function Demo() {
  return (
    <View class="gap-6">
      <CronScheduleEditor value="0 2 * * 1" />
      <CronScheduleEditor value="30 6 * * *" variant="flat" />
    </View>
  );
}
