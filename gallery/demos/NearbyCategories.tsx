import { View } from "nsh";
import { NearbyCategories } from "ely/travel";

/** 1817 NearbyCategories: what is near: a search box, and the kinds of place as a column of lit legends stepped by a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <NearbyCategories value={1} />
      <NearbyCategories value={4} variant="ink" />
    </View>
  );
}
