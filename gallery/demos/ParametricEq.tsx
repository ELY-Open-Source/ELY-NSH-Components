import { View } from "nsh";
import { ParametricEq } from "ely/audio";
import { sample } from "../samples/audio";

/** 1361 ParametricEq: a parametric equalizer worked one band at a time: the curve, the band picked, its width on a knob, and its frequency, gain and width as a list. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParametricEq bands={sample.eq_bands} values={sample.eq_values} widths={[0.7, 1.4, 2.5, 0.7]} />
      <ParametricEq bands={sample.eq_bands} values={sample.eq_values} widths={[0.5, 4, 1, 0.5]} variant="cells" />
    </View>
  );
}
