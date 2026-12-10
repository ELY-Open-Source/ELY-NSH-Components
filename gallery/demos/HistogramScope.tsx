import { View } from "nsh";
import { HistogramScope } from "ely/video";
import { sample } from "../samples/video";

/** 1412 HistogramScope: the histogram: the red, green and blue counts across the levels, with how much is clipped in the shadows and highlights. */
export function Demo() {
  return (
    <View class="gap-6">
      <HistogramScope values={sample.histogram} bands={sample.level_bands} clipped={["0.2%", "1.8%"]} />
      <HistogramScope values={sample.histogram} bands={sample.level_bands} clipped={["3.5%", "0%"]} variant="line" />
    </View>
  );
}
