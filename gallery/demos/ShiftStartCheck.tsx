import { View } from "nsh";
import { ShiftStartCheck } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0793 ShiftStartCheck: the checks before a shift: the items ticked under one parent box, a switch that says the driver is fit to drive, and the shift started by holding once all is ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShiftStartCheck items={sample.shift_checks} />
      <ShiftStartCheck items={sample.shift_checks} variant="dot" />
    </View>
  );
}
