import { View } from "nsh";
import { GraphicEq } from "ely/audio";
import { sample } from "../samples/audio";

/** 1362 GraphicEq: a graphic equalizer: a fader per fixed band, a preset to load, and a key to flatten every band. */
export function Demo() {
  return (
    <View class="gap-6">
      <GraphicEq bands={sample.geq_bands} gains={sample.geq_gains} presets={sample.eq_presets} />
      <GraphicEq bands={sample.geq_bands} gains={sample.geq_gains} presets={sample.eq_presets} variant="flush" />
    </View>
  );
}
