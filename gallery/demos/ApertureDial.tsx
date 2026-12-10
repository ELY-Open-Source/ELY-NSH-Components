import { View } from "nsh";
import { ApertureDial } from "ely/video";
import { sample } from "../samples/video";

/** 1449 ApertureDial: the aperture ring stepping through the f-stops, with a line on how deep the focus runs. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApertureDial stops={sample.f_stops} value={2} />
      <ApertureDial stops={sample.f_stops} value={6} variant="bare" />
    </View>
  );
}
