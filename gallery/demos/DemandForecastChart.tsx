import { View } from "nsh";
import { DemandForecastChart } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0753 DemandForecastChart: past demand and the forecast ahead as traces over the weeks, the horizon picked on a segment, with the forecast's error and bias as readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <DemandForecastChart ticks={sample.forecast_weeks} actual={sample.actual_demand} forecast={sample.forecast_demand} values={sample.forecast_values} />
      <DemandForecastChart ticks={sample.forecast_weeks} actual={sample.actual_demand} forecast={sample.forecast_demand} values={sample.forecast_values} variant="area" />
    </View>
  );
}
