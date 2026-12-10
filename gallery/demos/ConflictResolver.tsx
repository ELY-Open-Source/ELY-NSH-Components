import { View } from "nsh";
import { ConflictResolver } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1171 ConflictResolver: one merge conflict: our side and theirs side by side, a choice to keep ours, theirs or both, the result in an editor that takes hand edits, and a key to mark it resolved. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConflictResolver path={sample.code_path} ours={sample.conflict_ours} theirs={sample.conflict_theirs} />
      <ConflictResolver path={sample.code_path} ours={sample.conflict_ours} theirs={sample.conflict_theirs} variant="ink" />
    </View>
  );
}
