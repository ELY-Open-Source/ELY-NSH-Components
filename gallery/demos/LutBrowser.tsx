import { View } from "nsh";
import { LutBrowser } from "ely/video";
import { sample } from "../samples/video";

/** 1409 LutBrowser: the looks to load: a search, the LUTs with their source, the picture before and after, and the strength. */
export function Demo() {
  return (
    <View class="gap-6">
      <LutBrowser luts={sample.luts} sources={sample.lut_sources} before={sample.still} after={sample.still_graded} />
      <LutBrowser luts={sample.luts} sources={sample.lut_sources} before={sample.still} after={sample.still_graded} variant="fade" />
    </View>
  );
}
