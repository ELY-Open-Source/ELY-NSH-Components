import { View } from "nsh";
import { LimiterPanel } from "ely/audio";

/** 1353 LimiterPanel: a limiter: the output ceiling on a fader and as a big figure, the input and output peaks, and true-peak detection. */
export function Demo() {
  return (
    <View class="gap-6">
      <LimiterPanel ceiling={-1} levels={[-2.4, -1]} checked />
      <LimiterPanel ceiling={-0.3} levels={[0.8, -0.3]} variant="lcd" />
    </View>
  );
}
