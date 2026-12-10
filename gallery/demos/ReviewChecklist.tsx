import { View } from "nsh";
import { ReviewChecklist } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1169 ReviewChecklist: a reviewer's checklist: a ring of how much is ticked, the points to check with a hint each, a note, and keys to approve once all are ticked or to ask for changes. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewChecklist items={sample.review_points} hints={sample.review_hints} />
      <ReviewChecklist items={sample.review_points} hints={sample.review_hints} variant="card" />
    </View>
  );
}
