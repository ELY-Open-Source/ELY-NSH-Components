import { View } from "nsh";
import { ApiUsageChart } from "ely/saas";
import { sample } from "../samples/saas";

/** 1130 ApiUsageChart: calls to a workspace's API over time: totals and the error share on a strip, calls per day traced by outcome, and the share of the rate limit used. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApiUsageChart ticks={sample.days} ok={sample.api_ok} client={sample.api_client} server={sample.api_server} limit={50000} />
      <ApiUsageChart ticks={sample.days} ok={sample.api_ok} client={sample.api_client} server={sample.api_server} limit={40000} variant="area" />
    </View>
  );
}
