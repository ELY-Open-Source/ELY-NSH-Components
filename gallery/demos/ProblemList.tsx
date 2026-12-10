import { View } from "nsh";
import { ProblemList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0857 ProblemList: a patient's problem list: each problem with its code, onset and status, shown active, resolved or all, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProblemList rows={sample.problems} resolved={[3]} />
      <ProblemList rows={sample.problems} resolved={[3]} variant="striped" />
    </View>
  );
}
