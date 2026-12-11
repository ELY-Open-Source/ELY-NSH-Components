import { View } from "nsh";
import { CurtailmentLog } from "ely/energy";
import { sample } from "../samples/energy";

/** 2328 CurtailmentLog: curtailment: the energy lost in total, and each curtailment with when, how long, the energy lost and why, each to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CurtailmentLog times={sample.curtail_times} durations={sample.curtail_durations} lost={[18.4, 6.2, 31.0, 4.8]} reasons={sample.curtail_reasons} />
      <CurtailmentLog times={sample.curtail_times} durations={sample.curtail_durations} lost={[18.4, 6.2, 31.0, 4.8]} reasons={sample.curtail_reasons} variant="ledger" />
    </View>
  );
}
