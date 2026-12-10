import { View } from "nsh";
import { StorageUsage } from "ely/video";
import { sample } from "../samples/video";

/** 1438 StorageUsage: where the space goes: the space free as a reading with its trend, and the media, proxies, cache and renders as slices by size. */
export function Demo() {
  return (
    <View class="gap-6">
      <StorageUsage free="1.2 TB" trend={sample.free_trend} kinds={sample.storage_kinds} sizes={sample.storage_sizes} />
      <StorageUsage free="340 GB" trend={sample.free_trend} kinds={sample.storage_kinds} sizes={sample.storage_sizes} variant="donut" />
    </View>
  );
}
