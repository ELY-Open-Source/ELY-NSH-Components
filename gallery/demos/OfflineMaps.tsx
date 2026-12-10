import { View } from "nsh";
import { OfflineMaps } from "ely/car";
import { sample } from "../samples/car";

/** 1652 OfflineMaps: map regions kept on the car, each with its size, how much has downloaded, and a key to download or update. */
export function Demo() {
  return (
    <View class="gap-6">
      <OfflineMaps regions={sample.map_regions} sizes={sample.map_sizes} done={[100, 40, 0]} />
      <OfflineMaps regions={sample.map_regions} sizes={sample.map_sizes} done={[100, 40, 0]} variant="cells" />
    </View>
  );
}
