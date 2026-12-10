import { View } from "nsh";
import { PeerReview } from "ely/education";
import { sample } from "../samples/education";

/** 0965 PeerReview: reviewing a classmate's work: the piece and its author, a score for each criterion on a row of steps, a comment box, and a key that sends the review once every criterion is scored. */
export function Demo() {
  return (
    <View class="gap-6">
      <PeerReview title={sample.review_title} author={sample.review_author} criteria={sample.review_criteria} />
      <PeerReview title={sample.review_title} author="" criteria={sample.review_criteria} variant="bars" />
    </View>
  );
}
