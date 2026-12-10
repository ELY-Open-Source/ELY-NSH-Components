import { View } from "nsh";
import { DialogueTreeEditor } from "ely/game";
import { sample } from "../samples/game";

/** 2173 DialogueTreeEditor: writing branching dialogue: lines, choices, conditions and ends as nodes on a board, patched from one to the next, with the node count and a check for dead ends. */
export function Demo() {
  return (
    <View class="gap-6">
      <DialogueTreeEditor conversation={sample.conversations[0]} nodes={24} dead={0} />
      <DialogueTreeEditor conversation={sample.conversations[1]} nodes={9} dead={2} variant="blueprint" />
    </View>
  );
}
