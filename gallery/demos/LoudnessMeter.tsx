import { View } from "nsh";
import { LoudnessMeter } from "ely/audio";
import { sample } from "../samples/audio";

/** 1301 LoudnessMeter: loudness for delivery: integrated, short-term, range and true peak figures, the momentary level as a bar, the target to meet, and the short-term history. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoudnessMeter momentary={-13} integrated={-14.1} range={6.2} peak={-1} history={sample.loudness_history} />
      <LoudnessMeter momentary={-22} integrated={-23.4} range={9.8} peak={-2.6} history={sample.loudness_history} variant="area" />
    </View>
  );
}
