import { View } from "nsh";
import { EqualizerPresets } from "ely/audio";
import { sample } from "../samples/audio";

/** 1377 EqualizerPresets: listening presets for the equalizer: the presets to pick from, the chosen preset's curve as bars, and a key to save your own. */
export function Demo() {
  return (
    <View class="gap-6">
      <EqualizerPresets presets={sample.eq_presets} curves={sample.preset_curves} value={1} />
      <EqualizerPresets presets={sample.eq_presets} curves={sample.preset_curves} variant="card" />
    </View>
  );
}
