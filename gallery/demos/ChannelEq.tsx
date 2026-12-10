import { View } from "nsh";
import { ChannelEq } from "ely/audio";
import { sample } from "../samples/audio";

/** 1310 ChannelEq: a channel's four-band equalizer: the curve with a node per band and a bypass key, and the spectrum it shapes below. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelEq bands={sample.eq_bands} values={sample.eq_values} spectrum={sample.spectrum} />
      <ChannelEq bands={sample.eq_bands} values={sample.eq_values} spectrum={sample.spectrum} variant="outline" />
    </View>
  );
}
