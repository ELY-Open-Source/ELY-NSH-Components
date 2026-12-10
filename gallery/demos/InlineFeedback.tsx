import { View } from "nsh";
import { InlineFeedback } from "ely/education";
import { sample } from "../samples/education";

/** 0996 InlineFeedback: suggested edits on a student's draft: the draft and the suggested version side by side or merged with the changes counted, the teacher's notes on it as a thread, and a box for a general comment. */
export function Demo() {
  return (
    <View class="gap-6">
      <InlineFeedback before={sample.draft_before} after={sample.draft_after} authors={sample.note_authors} notes={sample.feedback_notes} times={sample.note_times} />
      <InlineFeedback before={sample.draft_before} after={sample.draft_after} authors={sample.note_authors} notes={sample.feedback_notes} times={sample.note_times} variant="unified" />
    </View>
  );
}
