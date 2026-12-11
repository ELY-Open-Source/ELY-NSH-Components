import { View } from "nsh";
import { FeedbackRating } from "ely/gov";
import { sample } from "../samples/gov";

/** 2428 FeedbackRating: rating a visit: a score, what went well as chips, a comment, and a send key once a score is given. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeedbackRating service={sample.service} />
      <FeedbackRating service={sample.service} variant="bars" />
    </View>
  );
}
