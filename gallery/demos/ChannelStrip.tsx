import { View } from "nsh";
import { ChannelStrip } from "ely/audio";
import { sample } from "../samples/audio";

/** 1293 ChannelStrip: one channel top to bottom: input gain and pan knobs, mute and solo keys, the fader beside its peak meter, and the channel name. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelStrip name={sample.mix_channels[1]} gain={3} pan={-0.2} level={-6} peak={-9} />
      <ChannelStrip name={sample.mix_channels[2]} gain={0} pan={0.3} level={-3} peak={-4} variant="accent" />
    </View>
  );
}
