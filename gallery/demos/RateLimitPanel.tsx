import { View } from "nsh";
import { RateLimitPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1223 RateLimitPanel: how close a client is to its rate limit: requests used on a gauge, what is left, the limit, window and reset, and the request rate over time. */
export function Demo() {
  return (
    <View class="gap-6">
      <RateLimitPanel limit={5000} used={4120} reset={1260} history={sample.request_rate} ticks={sample.metric_ticks} />
      <RateLimitPanel limit={5000} used={1300} reset={2400} history={sample.request_rate} ticks={sample.metric_ticks} variant="meter" />
    </View>
  );
}
