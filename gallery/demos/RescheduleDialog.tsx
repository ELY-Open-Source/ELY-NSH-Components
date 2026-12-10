import { signal, View } from "nsh";
import { RescheduleDialog } from "ely/medical";
import { Button } from "ely/ui";
import { sample } from "../samples/medical";

/** 0848 RescheduleDialog: moving an appointment in a dialog: the current time shown, a new date and time picked, and keys to move it or keep it. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.open_dialog} onPress={() => open.set(true)} />
      <RescheduleDialog open={open()} current={sample.next_visit} date={sample.today} onClose={() => open.set(false)} onMove={() => open.set(false)} />
    </View>
  );
}
