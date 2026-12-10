import { View } from "nsh";
import { OfflineRegion } from "ely/travel";
import { sample } from "../samples/travel";

/** 1821 OfflineRegion: maps kept for use offline: each region's download with its bar and state, a retry or cancel, and how much storage they take. */
export function Demo() {
  return (
    <View class="gap-6">
      <OfflineRegion regions={sample.regions} progress={sample.region_progress} states={sample.region_states} used={38} />
      <OfflineRegion regions={sample.regions} progress={sample.region_progress} states={sample.region_states} used={72} variant="summary" />
    </View>
  );
}
