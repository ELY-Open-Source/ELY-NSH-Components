import { View } from "nsh";
import { AlarmBanner } from "ely/industry";
import { sample } from "../samples/industry";

/** 2262 AlarmBanner: the alarm banner across the top: a lamp lit while alarms stand, the newest alarm's message, how many stand, and keys to acknowledge or silence. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlarmBanner message={sample.alarm_message} count={3} />
      <AlarmBanner message={sample.alarm_message} count={0} variant="info" />
    </View>
  );
}
