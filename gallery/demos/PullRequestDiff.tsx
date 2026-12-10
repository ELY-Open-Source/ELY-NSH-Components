import { View } from "nsh";
import { PullRequestDiff } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1167 PullRequestDiff: a pull request's changes file by file: a strip of files with their added and removed counts, the chosen file's diff side by side or unified, and a box to mark it viewed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PullRequestDiff files={sample.diff_files} befores={sample.diff_before} afters={sample.diff_after} />
      <PullRequestDiff files={sample.diff_files} befores={sample.diff_before} afters={sample.diff_after} variant="unified" />
    </View>
  );
}
