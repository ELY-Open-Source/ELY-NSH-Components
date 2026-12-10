import { View } from "nsh";
import { LiveCountdown } from "ely/video";
import { sample } from "../samples/video";

/** 1497 LiveCountdown: the count down to going live: the show's title, the time left, and a key to start now. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveCountdown title="Harbour Talk" target={sample.show_time} />
      <LiveCountdown title="Night Market" target={sample.show_time} variant="inline" />
    </View>
  );
}
