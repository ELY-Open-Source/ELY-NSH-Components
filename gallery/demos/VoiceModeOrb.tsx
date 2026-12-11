import { View } from "nsh";
import { VoiceModeOrb } from "ely/ai";

/** 2542 VoiceModeOrb: voice mode: a ring that swells with the voice level, the live waveform, whether the agent is listening, thinking or speaking, and keys to mute and end. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceModeOrb samples={[0, 0.4, 0.9, 0.3, -0.5, -0.8, -0.2, 0.1]} level={0.62} phase={2} />
      <VoiceModeOrb samples={[0, 0.2, 0.3, 0.1, -0.2, -0.3, -0.1, 0]} level={0.2} phase={0} muted variant="ink" />
    </View>
  );
}
