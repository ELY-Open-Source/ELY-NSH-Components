import { View } from "nsh";
import { TokenUsageChart } from "ely/ai";
import { sample } from "../samples/ai";

/** 2595 TokenUsageChart: tokens used over time: the total for the range picked, and input and output tokens each day as bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <TokenUsageChart days={sample.week_days} input={[820, 940, 1210, 760, 1380, 410, 300]} output={[210, 260, 330, 190, 402, 96, 70]} />
      <TokenUsageChart days={sample.week_days} input={[820, 940, 1210, 760, 1380, 410, 300]} output={[210, 260, 330, 190, 402, 96, 70]} variant="grouped" />
    </View>
  );
}
