import { View } from "nsh";
import { StopDetail } from "ely/travel";
import { sample } from "../samples/travel";

/** 1751 StopDetail: one stop: its name and code, the next departures on a rail with the first marked due, and a key to save the stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <StopDetail name={sample.stop_name} code={sample.stop_code} destinations={sample.stop_destinations} times={sample.stop_times} lines={sample.stop_lines} />
      <StopDetail name={sample.stop_name} code={sample.stop_code} destinations={sample.stop_destinations} times={sample.stop_times} lines={sample.stop_lines} variant="ledger" />
    </View>
  );
}
