import { View } from "nsh";
import { ReviewComment } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1168 ReviewComment: a review thread pinned to code: the commented lines with the range marked, then the thread under them with reply and resolve. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewComment path={sample.code_path} code={sample.code} marked={sample.code_marked} authors={sample.review_authors} comments={sample.review_comments} times={sample.review_times} />
      <ReviewComment path={sample.code_path} code={sample.code} marked={sample.code_marked} authors={sample.review_authors} comments={sample.review_comments} times={sample.review_times} variant="margin" />
    </View>
  );
}
