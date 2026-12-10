import { View } from "nsh";
import { CreatorAnalytics } from "ely/media";
import { sample } from "../samples/media";

/** 2022 CreatorAnalytics: a channel's numbers: views, watch time, subscribers and revenue as readings with their change and trace, over a span chosen at the top. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreatorAnalytics values={sample.metric_values} deltas={sample.metric_deltas} trends={sample.metric_trends} />
      <CreatorAnalytics values={sample.metric_values} deltas={sample.metric_deltas} trends={sample.metric_trends} variant="ink" />
    </View>
  );
}
