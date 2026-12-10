import { View } from "nsh";
import { AlertTimeline } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1207 AlertTimeline: when alerts fire: totals for the period, each alert's firings per hour as a heat grid, and the latest firings on a ledger. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlertTimeline alerts={sample.alert_names} hours={sample.hours} counts={sample.alert_counts} firings={sample.firings} times={sample.firing_times} />
      <AlertTimeline alerts={sample.alert_names} hours={sample.hours} counts={sample.alert_counts} firings={sample.firings} times={sample.firing_times} variant="dots" />
    </View>
  );
}
