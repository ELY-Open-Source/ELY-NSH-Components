import { View } from "nsh";
import { MarketIndexStrip } from "ely/finance";
import { sample } from "../samples/finance";

/** 0364 MarketIndexStrip: the main indices in a strip with their sparklines, one region at a time on a segmented switch. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarketIndexStrip regions={sample.indices} trends={[[1, 1.2, 1.1, 1.4], [2, 1.8, 1.9, 2.2], [3, 3.1, 2.9, 3.3]]} />
      <MarketIndexStrip regions={sample.indices} value={2} variant="ink" size="small" />
    </View>
  );
}
