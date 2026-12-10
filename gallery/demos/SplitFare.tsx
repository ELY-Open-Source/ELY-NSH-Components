import { View } from "nsh";
import { SplitFare } from "ely/travel";
import { sample } from "../samples/travel";

/** 1745 SplitFare: splitting the fare: the riders to split with, each one's share on a pie, and a key to send the requests. */
export function Demo() {
  return (
    <View class="gap-6">
      <SplitFare riders={sample.split_riders} fare={24} />
      <SplitFare riders={sample.split_riders} fare={24} variant="donut" />
    </View>
  );
}
