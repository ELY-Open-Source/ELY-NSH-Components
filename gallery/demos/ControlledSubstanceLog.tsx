import { View } from "nsh";
import { ControlledSubstanceLog } from "ely/medical";
import { sample } from "../samples/medical";

/** 0907 ControlledSubstanceLog: the register for a controlled medicine: the running balance large, each entry with who, what, kind and when, filtered by kind, and a key to record a count. */
export function Demo() {
  return (
    <View class="gap-6">
      <ControlledSubstanceLog drug={sample.controlled} balance={24} actors={sample.cs_actors} actions={sample.cs_actions} kinds={sample.cs_kinds} times={sample.cs_times} />
      <ControlledSubstanceLog drug={sample.controlled} balance={24} actors={sample.cs_actors} actions={sample.cs_actions} kinds={sample.cs_kinds} times={sample.cs_times} variant="lines" />
    </View>
  );
}
