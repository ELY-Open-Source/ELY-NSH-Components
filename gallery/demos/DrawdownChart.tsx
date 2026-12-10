import { View } from "nsh";
import { DrawdownChart } from "ely/finance";
import { sample } from "../samples/finance";

/** 0416 DrawdownChart: how far below its peak the account has been, as an area under zero, the worst drawdown and recovery time read out. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrawdownChart equity={[100, 104, 98, 92, 95, 103, 109, 101, 97, 112, 118]} ticks={sample.drawdown_ticks} />
      <DrawdownChart equity={[100, 104, 98, 92, 95, 103, 109, 101, 97, 112, 118]} ticks={sample.drawdown_ticks} variant="line" />
    </View>
  );
}
