import { View } from "nsh";
import { HealthTrendsDashboard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0928 HealthTrendsDashboard: health trends at a glance: the period picked, goals met this period against the last on a radar, and each tracked reading as a small trace in a grid. */
export function Demo() {
  return (
    <View class="gap-6">
      <HealthTrendsDashboard metrics={sample.trend_metrics} series={sample.trend_series} units={sample.trend_units} scores={sample.trend_scores} />
      <HealthTrendsDashboard metrics={sample.trend_metrics} series={sample.trend_series} units={sample.trend_units} scores={sample.trend_scores} variant="outline" />
    </View>
  );
}
