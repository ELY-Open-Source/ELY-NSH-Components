import { View } from "nsh";
import { MultibandCompressor } from "ely/audio";

/** 1363 MultibandCompressor: a compressor split into bands: the two crossover points, a threshold fader per band, and the gain each band takes off. */
export function Demo() {
  return (
    <View class="gap-6">
      <MultibandCompressor crossovers={[180, 2800]} thresholds={[0.6, 0.5, 0.7]} reductions={[0.3, 0.15, 0.4]} />
      <MultibandCompressor crossovers={[120, 5000]} thresholds={[0.4, 0.7, 0.5]} reductions={[0.6, 0.1, 0.2]} variant="dot" />
    </View>
  );
}
