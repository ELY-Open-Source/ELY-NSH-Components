import { View } from "nsh";
import { WeatherRadar } from "ely/gov";
import { sample } from "../samples/gov";

/** 2442 WeatherRadar: the weather radar loop: radar frames to step through with their times, and the rain scale beside them. */
export function Demo() {
  return (
    <View class="gap-6">
      <WeatherRadar frames={sample.radar_frames} times={sample.radar_times} value={0} />
      <WeatherRadar frames={sample.radar_frames} times={sample.radar_times} value={1} variant="peek" />
    </View>
  );
}
