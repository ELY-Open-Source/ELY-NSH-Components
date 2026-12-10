import { View } from "nsh";
import { DicomViewer } from "ely/medical";
import { sample } from "../samples/medical";

/** 0880 DicomViewer: reading an imaging series: the slice on screen, a rail to step through the slices with the slice number, the tool in hand, and keys to invert and reset. */
export function Demo() {
  return (
    <View class="gap-6">
      <DicomViewer series={sample.series[0]} slices={sample.photos.slice(1)} />
      <DicomViewer series={sample.series[1]} slices={sample.photos.slice(1)} variant="frame" />
    </View>
  );
}
