import { View } from "nsh";
import { LatencyHistogram } from "ely/ai";

/** 2594 LatencyHistogram: how long requests take: the median, p95 and p99, and every request's time as a histogram. */
export function Demo() {
  return (
    <View class="gap-6">
      <LatencyHistogram samples={[220, 240, 260, 250, 310, 280, 300, 270, 340, 390, 420, 260, 245, 1180, 230, 290, 310, 330, 2050, 275]} />
      <LatencyHistogram samples={[120, 140, 150, 160, 180, 175, 165, 190, 210, 640, 155, 170]} variant="ink" />
    </View>
  );
}
