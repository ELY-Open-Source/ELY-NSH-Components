import { View } from "nsh";
import { ParameterDrift } from "ely/industry";
import { sample } from "../samples/industry";

/** 2295 ParameterDrift: parameters drifting from their baseline: each parameter's recent trend, how far it has drifted, and the worst flagged. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParameterDrift params={sample.drift_params} trends={sample.drift_trends} drift={sample.drift_values} worst={1} />
      <ParameterDrift params={sample.drift_params} trends={sample.drift_trends} drift={sample.drift_values} worst={3} variant="bars" />
    </View>
  );
}
