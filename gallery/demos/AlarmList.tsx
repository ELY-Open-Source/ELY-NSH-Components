import { View } from "nsh";
import { AlarmList } from "ely/industry";
import { sample } from "../samples/industry";

/** 2261 AlarmList: the alarm list: chips to filter by priority, each alarm's time, tag, message, priority and state in a table, and the active and unacknowledged counts below. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmList rows={sample.alarms} counts={sample.alarm_counts} />
      <AlarmList rows={sample.alarms} counts={sample.alarm_counts} variant="ledger" />
    </View>
  );
}
