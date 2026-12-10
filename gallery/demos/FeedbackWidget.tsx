import { View } from "nsh";
import { FeedbackWidget } from "ely/saas";
import { sample } from "../samples/saas";

/** 1143 FeedbackWidget: a short note from a user: how the product feels on a scale, what it is about, what happened, whether they may be contacted, and a thank-you once sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeedbackWidget topics={sample.feedback_topics} />
      <FeedbackWidget topics={sample.feedback_topics} variant="bars" />
    </View>
  );
}
