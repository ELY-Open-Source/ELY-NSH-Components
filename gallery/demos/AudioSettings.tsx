import { View } from "nsh";
import { AudioSettings } from "ely/car";

/** 1658 AudioSettings: the sound: faders for bass, mid and treble with the overall level, and a pad that moves the sound between left and right, front and back. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudioSettings levels={[2, 0, -1, 0]} balance={[0.5, 0.5]} />
      <AudioSettings levels={[4, -2, 3, -6]} balance={[0.4, 0.7]} variant="flush" />
    </View>
  );
}
