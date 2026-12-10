import { View } from "nsh";
import { FxConversionPanel } from "ely/banking";
import { sample } from "../samples/banking";

/** 0510 FxConversionPanel: converting between two currencies: each picked, swapped with one key, the amount converted live at the cross rate. */
export function Demo() {
  return (
    <View class="gap-6">
      <FxConversionPanel currencies={sample.currencies} rates={[1, 0.9213, 0.7891, 156.42, 1.3644]} />
      <FxConversionPanel currencies={sample.currencies} rates={[1, 0.9213, 0.7891, 156.42, 1.3644]} variant="frame" size="small" />
    </View>
  );
}
