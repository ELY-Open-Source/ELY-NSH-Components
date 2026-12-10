import { View } from "nsh";
import { MonthlyCashflow } from "ely/banking";
import { sample } from "../samples/banking";

/** 0481 MonthlyCashflow: money in against money out by month as bars, the period's totals and net in a strip above. */
export function Demo() {
  return (
    <View class="gap-6">
      <MonthlyCashflow months={sample.months} inflow={[5200, 5200, 5480, 5200, 6100, 5200]} outflow={[4310, 4870, 3990, 5120, 4420, 4705]} currency="USD" />
      <MonthlyCashflow months={sample.months} inflow={[5200, 5200, 5480, 5200, 6100, 5200]} outflow={[4310, 4870, 3990, 5120, 4420, 4705]} currency="USD" variant="stacked" />
    </View>
  );
}
