import { View } from "nsh";
import { ReviewerList } from "ely/video";
import { sample } from "../samples/video";

/** 1472 ReviewerList: who reviews the cut: their faces with whether they are watching now, and a key to invite another. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewerList names={sample.reviewers} statuses={sample.reviewer_statuses} />
      <ReviewerList names={sample.reviewers} statuses={sample.reviewer_statuses} variant="roster" />
    </View>
  );
}
