import { View } from "nsh";
import { FileDiffApproval } from "ely/ai";
import { sample } from "../samples/ai";

/** 2558 FileDiffApproval: a file change to approve: the file, its lines before and after split or unified with the lines added and removed, and keys to reject or approve. */
export function Demo() {
  return (
    <View class="gap-6">
      <FileDiffApproval file="fares.py" before={sample.diff_before} after={sample.diff_after} />
      <FileDiffApproval file="fares.py" before={sample.diff_before} after={sample.diff_after} variant="unified" />
    </View>
  );
}
