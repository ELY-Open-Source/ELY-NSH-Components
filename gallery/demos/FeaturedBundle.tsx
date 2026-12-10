import { View } from "nsh";
import { FeaturedBundle } from "ely/game";
import { sample } from "../samples/game";

/** 2148 FeaturedBundle: a bundle on show: its picture and name, what is inside, the price against buying each part alone, the saving, and a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeaturedBundle picture={sample.shots[0]} name={sample.bundles[0]} contents={sample.bundle_contents} price={1800} alone={2900} />
      <FeaturedBundle picture={sample.shots[1]} name={sample.bundles[1]} contents={sample.bundle_contents} price={950} alone={1400} variant="frame" />
    </View>
  );
}
