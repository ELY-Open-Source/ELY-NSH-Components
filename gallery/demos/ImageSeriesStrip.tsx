import { View } from "nsh";
import { ImageSeriesStrip } from "ely/medical";
import { sample } from "../samples/medical";

/** 0881 ImageSeriesStrip: the series in an imaging study as a carousel of key images with each series named, how many series there are, and the one in view picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImageSeriesStrip images={sample.photos.slice(1)} series={sample.series} />
      <ImageSeriesStrip images={sample.photos.slice(1)} series={sample.series} variant="full" />
    </View>
  );
}
