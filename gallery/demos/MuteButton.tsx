import { View } from "nsh";
import { MuteButton } from "ely/social";

/** 1923 MuteButton: the microphone key: it crosses the mic out when muted, and while open a row of lamps shows your voice level. */
export function Demo() {
  return (
    <View class="gap-6">
      <MuteButton muted={false} level={0.55} />
      <MuteButton muted={true} level={0.55} variant="primary" size="large" />
    </View>
  );
}
