import { View } from "nsh";
import { SpeakerToggle } from "ely/social";

/** 1924 SpeakerToggle: where the call is heard: earpiece, speaker or headset as segments, and the call volume beneath. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeakerToggle route={0} volume={0.6} />
      <SpeakerToggle route={1} volume={0.9} variant="solid" />
    </View>
  );
}
