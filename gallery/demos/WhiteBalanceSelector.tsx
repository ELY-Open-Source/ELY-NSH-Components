import { View } from "nsh";
import { WhiteBalanceSelector } from "ely/video";
import { sample } from "../samples/video";

/** 1450 WhiteBalanceSelector: white balance: the presets as a column of modes, and the color temperature to drag. */
export function Demo() {
  return (
    <View class="gap-6">
      <WhiteBalanceSelector presets={sample.wb_presets} value={0} kelvin={5600} />
      <WhiteBalanceSelector presets={sample.wb_presets} value={2} kelvin={3200} variant="ink" />
    </View>
  );
}
