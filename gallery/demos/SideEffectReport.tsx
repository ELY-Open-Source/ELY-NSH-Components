import { View } from "nsh";
import { SideEffectReport } from "ely/medical";
import { sample } from "../samples/medical";

/** 0910 SideEffectReport: reporting a side effect: the medicine, what happened picked as chips, how bad on lit steps, when it began, whether it is still being taken, what happened in words, and a key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <SideEffectReport medicines={sample.meds.slice(0, 3)} effects={sample.side_effects} />
      <SideEffectReport medicines={sample.meds.slice(0, 3)} effects={sample.side_effects} variant="bare" />
    </View>
  );
}
