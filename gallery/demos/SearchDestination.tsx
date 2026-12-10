import { View } from "nsh";
import { SearchDestination } from "ely/car";
import { sample } from "../samples/car";

/** 1635 SearchDestination: where to: a search for an address or place, scoped to everywhere, along the route or saved places, with recent searches under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SearchDestination recent={sample.recent_searches} />
      <SearchDestination recent={[]} variant="inset" />
    </View>
  );
}
