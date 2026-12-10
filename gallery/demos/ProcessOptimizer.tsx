import { View } from "nsh";
import { ProcessOptimizer } from "ely/industry";
import { sample } from "../samples/industry";

/** 2290 ProcessOptimizer: the process optimizer's advice: each setpoint now and as recommended side by side, the saving expected, and a key to apply the recommendation. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProcessOptimizer settings={sample.opt_settings} values={sample.opt_values} saving="310 kW, 4.2%" />
      <ProcessOptimizer settings={sample.opt_settings} values={sample.opt_values} saving="120 kW, 1.6%" variant="columns" />
    </View>
  );
}
