import { View } from "nsh";
import { RecentDestinations } from "ely/car";
import { sample } from "../samples/car";

/** 1647 RecentDestinations: places driven to lately, each a row that slides to pin, share or delete it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecentDestinations places={sample.recent_places} addresses={sample.recent_addresses} />
      <RecentDestinations places={sample.recent_places} addresses={sample.recent_addresses} variant="plates" />
    </View>
  );
}
