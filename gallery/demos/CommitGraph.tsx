import { View } from "nsh";
import { CommitGraph } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1164 CommitGraph: how branches split and meet: each commit plotted by order and branch lane, colored by branch, over the list of messages tagged with their branch. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommitGraph branches={sample.branches} lanes={sample.commit_lanes} messages={sample.commit_messages} />
      <CommitGraph branches={sample.branches} lanes={sample.commit_lanes} messages={sample.commit_messages} variant="bubbles" />
    </View>
  );
}
