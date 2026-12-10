import { View } from "nsh";
import { ControlPlan } from "ely/industry";
import { sample } from "../samples/industry";

/** 2258 ControlPlan: the control plan for a part: the phase to show, and each characteristic with its specification, how it is checked, how often, and what to do when it fails. */
export function Demo() {
  return (
    <View class="gap-6">
      <ControlPlan part="Bracket B-12" rows={sample.control_rows} phase={2} />
      <ControlPlan part="Housing H-4" rows={sample.control_rows} phase={1} variant="ledger" />
    </View>
  );
}
