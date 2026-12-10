import { View } from "nsh";
import { HeadroomIndicator } from "ely/audio";

/** 1309 HeadroomIndicator: how much room is left before clipping: the peak as a bar of LEDs, the headroom left as a big figure, and a lamp lit once the peak passes the ceiling. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeadroomIndicator peak={-4.2} ceiling={-1} />
      <HeadroomIndicator peak={-0.4} ceiling={-1} variant="lcd" />
    </View>
  );
}
