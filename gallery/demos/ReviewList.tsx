import { View } from "nsh";
import { ReviewList } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0600 ReviewList: reviews as cards, each with its author, date, text and stars on a lamp bar, sorted newest, highest or lowest on a strip, more loaded at the foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewList authors={sample.reviewers} texts={sample.reviews} stars={sample.review_stars} dates={sample.review_dates} />
      <ReviewList authors={sample.reviewers} texts={sample.reviews} stars={sample.review_stars} dates={sample.review_dates} variant="rail" />
    </View>
  );
}
