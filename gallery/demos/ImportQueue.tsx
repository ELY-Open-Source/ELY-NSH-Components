import { View } from "nsh";
import { ImportQueue } from "ely/video";
import { sample } from "../samples/video";

/** 1429 ImportQueue: files waiting to come in: a drop field, the files with size and date, and a key to start the import. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImportQueue files={sample.import_files} sizes={sample.import_sizes} dates={sample.import_dates} />
      <ImportQueue files={sample.import_files} sizes={sample.import_sizes} dates={sample.import_dates} variant="strip" />
    </View>
  );
}
