import { View } from "nsh";
import { AmpEnvelope } from "ely/audio";

/** 1314 AmpEnvelope: how a note's volume rises and falls: the attack, decay, sustain and release curve, the four as figures, and how much velocity changes the level. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmpEnvelope values={[0.005, 0.25, 0.65, 0.4]} velocity={0.6} />
      <AmpEnvelope values={[0.4, 0.8, 0.5, 1.6]} velocity={0.2} variant="inverse" />
    </View>
  );
}
