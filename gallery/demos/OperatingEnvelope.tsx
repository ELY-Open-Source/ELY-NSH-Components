import { View } from "nsh";
import { OperatingEnvelope } from "ely/industry";
import { sample } from "../samples/industry";

/** 2298 OperatingEnvelope: the safe operating envelope: the operating point on a pad of two variables, a lamp while inside the envelope, and the envelope's limits. */
export function Demo() {
  return (
    <View class="gap-6">
      <OperatingEnvelope point={[0.48, 0.55]} limits={sample.envelope_limits} />
      <OperatingEnvelope point={[0.86, 0.4]} limits={sample.envelope_limits} variant="scope" />
    </View>
  );
}
