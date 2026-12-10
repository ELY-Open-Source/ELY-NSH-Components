import { View } from "nsh";
import { ShiftReport } from "ely/industry";
import { sample } from "../samples/industry";

/** 2225 ShiftReport: the end-of-shift report: the shift and its date, the shift's output, scrap and downtime, notes for the next shift, and a key to hand over. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShiftReport shift="Shift B" date="Apr 4" figures={sample.shift_figures} notes={sample.shift_notes} />
      <ShiftReport shift="Shift C" date="Apr 4" figures={sample.shift_figures} notes="" variant="ink" />
    </View>
  );
}
