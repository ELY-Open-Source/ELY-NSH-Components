import { View } from "nsh";
import { MergeBox } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1170 MergeBox: the merge gate of a pull request: whether it can merge, each check with its state, a box to delete the branch after, and a split key that merges by the chosen method. */
export function Demo() {
  return (
    <View class="gap-6">
      <MergeBox checks={sample.check_names} states={sample.check_states} />
      <MergeBox checks={sample.check_names} states={sample.check_states} invalid={true} variant="inset" />
    </View>
  );
}
