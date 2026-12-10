import { View } from "nsh";
import { ReverbPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1350 ReverbPanel: a reverb: the kind of room as cards, room size and decay on a double knob, the pre-delay, and the mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReverbPanel rooms={sample.reverb_types} room={1} space={0.6} decay={0.5} predelay={24} mix={0.25} />
      <ReverbPanel rooms={sample.reverb_types} space={0.3} decay={0.8} predelay={60} mix={0.4} variant="list" />
    </View>
  );
}
