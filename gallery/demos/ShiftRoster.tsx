import { View } from "nsh";
import { ShiftRoster } from "ely/gov";
import { sample } from "../samples/gov";

/** 2501 ShiftRoster: the duty roster: who is on duty now, and the shifts across the week with each officer's post. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShiftRoster start="2026-12-07" shifts={sample.shifts} onDuty={sample.on_duty} />
      <ShiftRoster start="2026-12-07" shifts={sample.shifts} onDuty={sample.on_duty} variant="day" />
    </View>
  );
}
