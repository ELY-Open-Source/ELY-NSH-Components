import { View } from "nsh";
import { HistogramOverlay } from "ely/video";
import { sample } from "../samples/video";

/** 1460 HistogramOverlay: a small live histogram over the picture, with lamps when the shadows or highlights clip. */
export function Demo() {
  return (
    <View class="gap-6">
      <HistogramOverlay values={sample.luma_histogram} clipping={2} />
      <HistogramOverlay values={sample.luma_histogram} clipping={1} variant="line" />
    </View>
  );
}
