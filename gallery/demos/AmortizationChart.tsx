import { View } from "nsh";
import { AmortizationChart } from "ely/banking";

/** 0559 AmortizationChart: how a loan pays down: the balance falling year by year as a line, each year's principal stacked on its interest as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmortizationChart principal={320000} rate={6.15} years={30} currency="USD" />
      <AmortizationChart principal={25000} rate={7.9} years={5} currency="USD" variant="area" />
    </View>
  );
}
