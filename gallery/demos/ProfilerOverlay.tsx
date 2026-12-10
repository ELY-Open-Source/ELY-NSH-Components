import { View } from "nsh";
import { ProfilerOverlay } from "ely/game";
import { sample } from "../samples/game";

/** 2180 ProfilerOverlay: where the frame goes: the main numbers in a strip, each system's share of the frame as tiles, and a key to hold the capture still. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfilerOverlay systems={sample.systems} ms={[1.8, 2.4, 0.9, 1.1, 0.6]} readings={["4.1 ms", "5.2 ms", "1 284", "1.9 GB"]} />
      <ProfilerOverlay systems={sample.systems} ms={[3.8, 4.4, 1.9, 2.1, 1.6]} readings={["9.8 ms", "11.0 ms", "3 902", "3.4 GB"]} variant="outline" />
    </View>
  );
}
