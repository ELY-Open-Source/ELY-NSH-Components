import { View } from "nsh";
import { BitrateGraph } from "ely/video";
import { sample } from "../samples/video";

/** 1484 BitrateGraph: the bitrate over the last minutes as a trace, with the rate now against the target. */
export function Demo() {
  return (
    <View class="gap-6">
      <BitrateGraph rates={sample.bitrates} ticks={sample.bitrate_ticks} target={6000} />
      <BitrateGraph rates={sample.bitrates} ticks={sample.bitrate_ticks} target={4500} variant="area" />
    </View>
  );
}
