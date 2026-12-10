import { View } from "nsh";
import { ReviewModeration } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0697 ReviewModeration: reviews waiting for a decision, the flagged ones first when asked, each with its author, stars and text and keys to publish or reject it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewModeration authors={sample.reviewers} texts={sample.reviews} stars={sample.review_stars} flagged={[1]} />
      <ReviewModeration authors={sample.reviewers} texts={sample.reviews} stars={sample.review_stars} flagged={[1]} variant="rail" />
    </View>
  );
}
