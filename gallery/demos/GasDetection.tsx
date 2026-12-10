import { View } from "nsh";
import { GasDetection } from "ely/industry";
import { sample } from "../samples/industry";

/** 2269 GasDetection: gas detectors in an area: each gas's level as a meter with alarm zones, the readings with units, and a lamp when any is in alarm. */
export function Demo() {
  return (
    <View class="gap-6">
      <GasDetection area="Tank farm" gases={sample.gases} levels={[0.08, 0.12, 0.05, 0.2]} readings={sample.gas_readings} />
      <GasDetection area="Compressor house" gases={sample.gases} levels={[0.62, 0.1, 0.04, 0.35]} readings={sample.gas_readings} variant="mono" />
    </View>
  );
}
