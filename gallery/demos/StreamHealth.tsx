import { View } from "nsh";
import { StreamHealth } from "ely/video";
import { sample } from "../samples/video";

/** 1483 StreamHealth: how the stream is holding up: the link bars with a health lamp, and the bitrate, frame rate, dropped frames and round trip. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreamHealth bars={4} figures={sample.health_figures} />
      <StreamHealth bars={2} figures={sample.health_figures} variant="ink" />
    </View>
  );
}
