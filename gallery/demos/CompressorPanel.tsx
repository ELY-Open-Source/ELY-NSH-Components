import { View } from "nsh";
import { CompressorPanel } from "ely/audio";

/** 1352 CompressorPanel: a compressor: the in to out curve with its knee, threshold and ratio knobs, attack and release on a double knob, and the gain it takes off. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompressorPanel points={[0, 0, 0.6, 0.6, 1, 0.75]} threshold={-18} ratio={4} times={[0.2, 0.5]} reduction={0.25} />
      <CompressorPanel points={[0, 0, 0.4, 0.4, 1, 0.5]} threshold={-30} ratio={10} times={[0.05, 0.3]} reduction={0.6} variant="dots" />
    </View>
  );
}
