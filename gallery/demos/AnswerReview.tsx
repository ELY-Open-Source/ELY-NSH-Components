import { View } from "nsh";
import { AnswerReview } from "ely/education";
import { sample } from "../samples/education";

/** 0981 AnswerReview: going back over a marked test: each question with the learner's answer, the right one and the mark in a table; the row chosen shows why the answer is right. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnswerReview rows={sample.review_rows} reasons={sample.review_reasons} />
      <AnswerReview rows={sample.review_rows} reasons={sample.review_reasons} variant="ledger" />
    </View>
  );
}
