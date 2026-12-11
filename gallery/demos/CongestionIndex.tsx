import { View } from "nsh";
import { CongestionIndex } from "ely/gov";
import { sample } from "../samples/gov";

/** 2473 CongestionIndex: the city congestion index: the index now with its change and trace, its level as a badge, and today against a usual day by hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <CongestionIndex index={6.4} change="+0.8" today={[2.1, 3.4, 6.4, 7.2, 5.1, 4.0, 6.8]} usual={[2.0, 3.1, 5.6, 6.1, 4.8, 3.9, 6.2]} hours={sample.hours} />
      <CongestionIndex index={2.6} change="-0.4" today={[1.8, 2.2, 2.6, 2.9, 2.4, 2.1, 2.6]} usual={[2.0, 3.1, 5.6, 6.1, 4.8, 3.9, 6.2]} hours={sample.hours} variant="ink" />
    </View>
  );
}
