import { View } from "nsh";
import { ElevationProfile } from "ely/travel";
import { sample } from "../samples/travel";

/** 1820 ElevationProfile: the ups and downs of a route: the height along it as a trace, and the climb, descent and highest point in cells beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ElevationProfile heights={sample.heights} ticks={sample.height_ticks} figures={sample.height_figures} />
      <ElevationProfile heights={sample.heights} ticks={sample.height_ticks} figures={sample.height_figures} variant="line" />
    </View>
  );
}
