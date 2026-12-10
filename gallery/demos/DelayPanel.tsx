import { View } from "nsh";
import { DelayPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1351 DelayPanel: an echo: the note length synced to the song or a tapped tempo, the feedback, ping-pong between sides, and the mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <DelayPanel notes={sample.delay_notes} note={2} tempo={124} feedback={0.45} mix={0.3} />
      <DelayPanel notes={sample.delay_notes} tempo={90} feedback={0.7} mix={0.5} variant="ink" />
    </View>
  );
}
