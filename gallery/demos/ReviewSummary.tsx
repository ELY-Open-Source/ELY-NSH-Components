import { View } from "nsh";
import { ReviewSummary } from "ely/commerce";

/** 0599 ReviewSummary: the average rating as a large figure over a bar for each star count, five down to one; a bar's key filters the reviews to that count. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewSummary average={4.6} counts={[812, 214, 61, 18, 22]} />
      <ReviewSummary average={3.9} counts={[96, 71, 40, 12, 9]} variant="dot" size="large" />
    </View>
  );
}
