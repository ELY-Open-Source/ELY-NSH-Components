import { View } from "nsh";
import { LoanCalculator } from "ely/banking";

/** 0551 LoanCalculator: a loan worked out as it is set: amount and term on sliders, the rate typed, the monthly payment large and the split of principal and interest as a donut. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoanCalculator amount={25000} term={60} rate={7.9} currency="USD" />
      <LoanCalculator amount={320000} term={360} rate={6.15} currency="USD" variant="pie" />
    </View>
  );
}
