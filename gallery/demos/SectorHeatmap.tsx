import { View } from "nsh";
import { SectorHeatmap } from "ely/finance";
import { sample } from "../samples/finance";

/** 0371 SectorHeatmap: sectors as tiles sized by weight and shaded by the day's move, the scale on a legend. */
export function Demo() {
  return (
    <View class="gap-6">
      <SectorHeatmap sectors={sample.sectors} weights={[31, 13, 12, 10, 9, 8, 6, 4, 4, 3]} moves={sample.sector_moves} />
      <SectorHeatmap sectors={sample.sectors} weights={[31, 13, 12, 10, 9, 8, 6, 4, 4, 3]} moves={sample.sector_moves} variant="outline" />
    </View>
  );
}
