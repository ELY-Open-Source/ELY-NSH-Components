import { View } from "nsh";
import { GitPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1261 GitPanel: source control in an editor: the branch, the changed files with their status to tick for staging, a commit message, and a split key to commit or commit and push. */
export function Demo() {
  return (
    <View class="gap-6">
      <GitPanel branch="feat/login" files={sample.changed_files} statuses={sample.file_statuses} staged={sample.staged_files} />
      <GitPanel branch="feat/login" files={sample.changed_files} statuses={sample.file_statuses} staged={sample.staged_files} variant="cards" />
    </View>
  );
}
