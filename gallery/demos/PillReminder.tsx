import { View } from "nsh";
import { PillReminder } from "ely/medical";
import { sample } from "../samples/medical";

/** 0896 PillReminder: a dose that is due: the medicine, the dose time on segments, a lamp lit while it is due, a key to mark it taken and keys to snooze. */
export function Demo() {
  return (
    <View class="gap-6">
      <PillReminder medicine={sample.reminder_med} time="08:00" lit={true} />
      <PillReminder medicine={sample.reminder_med} time="20:00" lit={false} variant="lcd" size="large" />
    </View>
  );
}
