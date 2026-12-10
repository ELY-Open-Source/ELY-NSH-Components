import { View } from "nsh";
import { RebalancePanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0410 RebalancePanel: targets set per holding on percent sliders, the trades that would get there listed and run on one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RebalancePanel holdings={sample.funds} weights={[52, 20, 13, 9, 6]} value={248310} />
      <RebalancePanel holdings={sample.funds} weights={[52, 20, 13, 9, 6]} value={248310} variant="steps" />
    </View>
  );
}
