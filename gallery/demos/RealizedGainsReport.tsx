import { View } from "nsh";
import { RealizedGainsReport } from "ely/finance";
import { sample } from "../samples/finance";

/** 0412 RealizedGainsReport: the year's realised gains split short and long term on a stacked bar per month, the totals and the CSV export. */
export function Demo() {
  return (
    <View class="gap-6">
      <RealizedGainsReport years={sample.tax_years} months={[[120, 0], [0, 340], [-60, 80], [210, 0], [0, 0], [90, 410], [40, 0], [0, 120], [180, 60], [-30, 0], [70, 220], [150, 90]]} totals={sample.gain_totals} />
      <RealizedGainsReport years={sample.tax_years} months={[[120, 0], [0, 340], [-60, 80], [210, 0], [0, 0], [90, 410]]} totals={sample.gain_totals} variant="grouped" />
    </View>
  );
}
