import { View } from "nsh";
import { MuteSoloBar } from "ely/audio";
import { sample } from "../samples/audio";

/** 1297 MuteSoloBar: mute and solo for every channel in two rows of keys, with a count of what is muted and soloed and a key to clear both. */
export function Demo() {
  return (
    <View class="gap-6">
      <MuteSoloBar channels={sample.mix_channels} muted={[2]} soloed={[0]} />
      <MuteSoloBar channels={sample.mix_channels} variant="accent" />
    </View>
  );
}
