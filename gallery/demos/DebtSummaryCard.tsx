import { View } from "nsh";
import { DebtSummaryCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0563 DebtSummaryCard: all debt together: the total with its change and trend, each kind's share as a donut, monthly payments and average rate in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <DebtSummaryCard total="$41,206" change="-$820" trend={[44.1, 43.4, 42.6, 42.0, 41.2]} kinds={sample.debt_kinds} amounts={[18400, 12900, 6200, 3706]} figures={sample.debt_figures} />
      <DebtSummaryCard total="$41,206" change="+$140" trend={[41.0, 41.2]} kinds={sample.debt_kinds} amounts={[18400, 12900, 6200, 3706]} figures={sample.debt_figures} variant="ink" />
    </View>
  );
}
