import { View } from "nsh";
import { OnCallSchedule } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1208 OnCallSchedule: who is on call: the person on call now with their rotation, shifts this week and keys to message or page them, over the week's shifts. */
export function Demo() {
  return (
    <View class="gap-6">
      <OnCallSchedule start="2026-12-07" shifts={sample.shifts} current={sample.on_call} rotation={sample.rotation} />
      <OnCallSchedule start="2026-12-07" shifts={sample.shifts} current={sample.on_call} rotation={sample.rotation} variant="day" />
    </View>
  );
}
