import { View } from "nsh";
import { MonthlyEnergyReport } from "ely/home";
import { sample } from "../samples/home";

/** 1576 MonthlyEnergyReport: the month's energy report: the totals, where the energy went as a pie, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MonthlyEnergyReport month="November 2026" values={sample.report_values} shares={sample.report_shares} />
      <MonthlyEnergyReport month="October 2026" values={sample.report_values} shares={sample.report_shares} variant="donut" />
    </View>
  );
}
