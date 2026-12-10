import { View } from "nsh";
import { CallQuality } from "ely/social";
import { sample } from "../samples/social";

/** 1931 CallQuality: how well a call is carried: signal bars with a verdict, and on request the round trip, packet loss and bitrate. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallQuality bars={4} figures={sample.call_figures} />
      <CallQuality bars={1} figures={sample.call_figures} variant="ink" />
    </View>
  );
}
