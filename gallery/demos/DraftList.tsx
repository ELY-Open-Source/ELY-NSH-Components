import { View } from "nsh";
import { DraftList } from "ely/media";
import { sample } from "../samples/media";

/** 2020 DraftList: unfinished uploads: a table of drafts with their state and last edit, a press opening one, and a new-draft key. */
export function Demo() {
  return (
    <View class="gap-6">
      <DraftList titles={sample.video_titles} states={sample.draft_states} edited={sample.edited} />
      <DraftList titles={sample.video_titles} states={sample.draft_states} edited={sample.edited} variant="ledger" />
    </View>
  );
}
