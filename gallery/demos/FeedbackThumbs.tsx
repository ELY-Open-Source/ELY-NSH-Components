import { View } from "nsh";
import { FeedbackThumbs } from "ely/ai";

/** 2538 FeedbackThumbs: rating a reply: a good and a bad key, and after bad, the reasons to tick, a note and a key to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeedbackThumbs />
      <FeedbackThumbs variant="accent" />
    </View>
  );
}
