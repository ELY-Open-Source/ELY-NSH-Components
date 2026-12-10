import { View } from "nsh";
import { AlgoOrderPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0390 AlgoOrderPanel: a working algorithm: strategy, participation and window set, its fill progress scanning across and start or pause on one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlgoOrderPanel qty={50000} filled={18250} running window={sample.algo_window} />
      <AlgoOrderPanel qty={50000} filled={0} window={sample.algo_window} variant="ink" size="small" />
    </View>
  );
}
