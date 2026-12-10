import { View } from "nsh";
import { VisitReminder } from "ely/medical";
import { sample } from "../samples/medical";

/** 0850 VisitReminder: a reminder of a coming visit: what and when, what to bring, keys to confirm or reschedule, and a switch for an earlier reminder. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisitReminder visit={sample.reminder_visit} bring={sample.reminder_bring} time={sample.reminder_time} />
      <VisitReminder visit={sample.reminder_visit} bring={sample.reminder_bring} time={sample.reminder_time} variant="row" />
    </View>
  );
}
