import { View } from "nsh";
import { ExportPresetList } from "ely/video";
import { sample } from "../samples/video";

/** 1475 ExportPresetList: the export presets with what each makes, and an export key with the other presets in its menu. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExportPresetList presets={sample.export_presets} details={sample.export_details} />
      <ExportPresetList presets={sample.export_presets} details={sample.export_details} variant="index" />
    </View>
  );
}
