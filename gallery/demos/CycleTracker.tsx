import { View } from "nsh";
import { CycleTracker } from "ely/medical";
import { sample } from "../samples/medical";

/** 0922 CycleTracker: a menstrual cycle: the day of the cycle in cells, the phase it falls in from period to luteal, today's symptoms picked as chips, and a key to log them. */
export function Demo() {
  return (
    <View class="gap-6">
      <CycleTracker day={14} cycle={28} period={5} symptoms={sample.cycle_symptoms} />
      <CycleTracker day={3} cycle={30} period={5} symptoms={sample.cycle_symptoms} variant="numbered" />
    </View>
  );
}
