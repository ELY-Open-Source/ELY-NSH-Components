import { View } from "nsh";
import { SpacedRepetition } from "ely/education";
import { sample } from "../samples/education";

/** 0942 SpacedRepetition: today's review queue: new, learning and due counts on a strip, the reviews done each day of recent weeks as a heat grid, and a key that starts the session. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpacedRepetition counts={sample.review_counts} weeks={sample.review_weeks} reviews={sample.reviews} />
      <SpacedRepetition counts={sample.review_counts} weeks={sample.review_weeks} reviews={sample.reviews} variant="dots" />
    </View>
  );
}
