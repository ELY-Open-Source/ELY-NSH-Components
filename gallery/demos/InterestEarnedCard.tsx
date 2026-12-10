import { View } from "nsh";
import { InterestEarnedCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0487 InterestEarnedCard: interest earned this year as a figure, each month's interest as a line, the rate and payment day listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <InterestEarnedCard total={184.62} monthly={[28.1, 29.4, 30.2, 31.0, 32.6, 33.3]} months={sample.months} terms={sample.interest_terms} currency="USD" />
      <InterestEarnedCard total={184.62} monthly={[28.1, 29.4, 30.2, 31.0, 32.6, 33.3]} months={sample.months} terms={sample.interest_terms} currency="USD" variant="area" />
    </View>
  );
}
