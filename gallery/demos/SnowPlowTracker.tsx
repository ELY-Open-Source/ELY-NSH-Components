import { View } from "nsh";
import { SnowPlowTracker } from "ely/gov";
import { sample } from "../samples/gov";

/** 2484 SnowPlowTracker: tracking the snow ploughs: when positions last came in, the ploughs plotted by what they are doing, and each plough's route and progress. */
export function Demo() {
  return (
    <View class="gap-6">
      <SnowPlowTracker points={sample.plough_points} rows={sample.plough_rows} updated={1765267200000} />
      <SnowPlowTracker points={sample.plough_points} rows={sample.plough_rows} updated={1765267200000} variant="bubble" />
    </View>
  );
}
