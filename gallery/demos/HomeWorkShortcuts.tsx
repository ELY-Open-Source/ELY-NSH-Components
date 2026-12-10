import { View } from "nsh";
import { HomeWorkShortcuts } from "ely/car";
import { sample } from "../samples/car";

/** 1648 HomeWorkShortcuts: two cards to set off home or to work, each with the time it takes now. */
export function Demo() {
  return (
    <View class="gap-6">
      <HomeWorkShortcuts times={sample.commute_times} />
      <HomeWorkShortcuts times={sample.commute_times} variant="rail" />
    </View>
  );
}
