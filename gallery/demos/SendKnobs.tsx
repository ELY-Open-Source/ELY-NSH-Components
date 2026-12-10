import { View } from "nsh";
import { SendKnobs } from "ely/audio";
import { sample } from "../samples/audio";

/** 1295 SendKnobs: a channel's sends to the effect returns: a knob per send with its name, and whether each send taps before or after the fader. */
export function Demo() {
  return (
    <View class="gap-6">
      <SendKnobs sends={sample.send_names} levels={sample.send_levels} taps={[0, 0, 1]} />
      <SendKnobs sends={sample.send_names} levels={sample.send_levels} taps={[1, 0, 0]} variant="inverse" />
    </View>
  );
}
