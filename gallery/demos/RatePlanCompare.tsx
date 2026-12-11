import { View } from "nsh";
import { RatePlanCompare } from "ely/energy";
import { sample } from "../samples/energy";

/** 2378 RatePlanCompare: rate plans side by side: each plan's rates and fees, the one that would cost least marked, and a plan to switch to. */
export function Demo() {
  return (
    <View class="gap-6">
      <RatePlanCompare plans={sample.rate_plans} values={sample.rate_values} best={1} />
      <RatePlanCompare plans={sample.rate_plans} values={sample.rate_values} best={2} variant="columns" />
    </View>
  );
}
