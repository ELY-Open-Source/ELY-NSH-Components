import { View } from "nsh";
import { RepaymentSchedule } from "ely/banking";

/** 0557 RepaymentSchedule: every payment of a loan as an outline: each year's totals, opened to its months with principal, interest and the balance left. */
export function Demo() {
  return (
    <View class="gap-6">
      <RepaymentSchedule principal={25000} rate={7.9} months={36} />
      <RepaymentSchedule principal={25000} rate={7.9} months={36} variant="outline" />
    </View>
  );
}
