import { View } from "nsh";
import { ProductionCurve } from "ely/energy";
import { sample } from "../samples/energy";

/** 2395 ProductionCurve: well production: cumulative oil, gas and water, and the daily rates of each over time. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductionCurve totals={sample.production_totals} days={sample.months} rates={sample.production_rates} />
      <ProductionCurve totals={sample.production_totals} days={sample.months} rates={sample.production_rates} variant="area" />
    </View>
  );
}
