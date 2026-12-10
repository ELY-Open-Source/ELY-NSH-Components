import { View } from "nsh";
import { AnalystRatingBar } from "ely/finance";

/** 0422 AnalystRatingBar: analyst ratings as one stacked bar from strong buy to sell, the consensus on a badge and the count beside. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnalystRatingBar counts={[14, 11, 9, 2, 1]} />
      <AnalystRatingBar counts={[2, 5, 18, 6, 3]} variant="grouped" />
    </View>
  );
}
