import { View } from "nsh";
import { BusRouting } from "ely/audio";
import { sample } from "../samples/audio";

/** 1300 BusRouting: which tracks feed which buses: a patch bay of track outputs to bus inputs, and a line counting the patches. */
export function Demo() {
  return (
    <View class="gap-6">
      <BusRouting tracks={sample.mix_channels} buses={sample.bus_names} patches={sample.bus_patches} />
      <BusRouting tracks={sample.mix_channels} buses={sample.bus_names} patches={sample.bus_patches} variant="ink" />
    </View>
  );
}
