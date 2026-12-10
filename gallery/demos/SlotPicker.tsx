import { View } from "nsh";
import { SlotPicker } from "ely/medical";
import { sample } from "../samples/medical";

/** 0839 SlotPicker: picking an appointment time: a day on the calendar, that day's open times as rows, the pick read back as day and time, and a key to hold it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SlotPicker day={sample.today} slots={sample.slots} />
      <SlotPicker day={sample.today} slots={[]} variant="plain" />
    </View>
  );
}
