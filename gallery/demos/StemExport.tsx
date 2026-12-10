import { View } from "nsh";
import { StemExport } from "ely/audio";
import { sample } from "../samples/audio";

/** 1381 StemExport: exporting each part of the song as its own file: the stems to include, the format, the progress, and the export key. */
export function Demo() {
  return (
    <View class="gap-6">
      <StemExport stems={sample.stems} chosen={sample.stems} formats={sample.export_formats} progress={0} />
      <StemExport stems={sample.stems} chosen={sample.stems_chosen} formats={sample.export_formats} progress={0.6} loading variant="card" />
    </View>
  );
}
