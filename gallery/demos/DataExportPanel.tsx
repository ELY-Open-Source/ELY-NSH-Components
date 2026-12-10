import { View } from "nsh";
import { DataExportPanel } from "ely/saas";
import { sample } from "../samples/saas";

/** 1132 DataExportPanel: taking a workspace's data out: the sets ticked, a format and a date span, an export key, and the exports in progress with their share done. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataExportPanel sets={sample.export_sets} files={sample.export_files} progress={[1, 0.42, 0]} states={[2, 1, 0]} />
      <DataExportPanel sets={sample.export_sets} files={sample.export_files} progress={[1, 0.42, 0]} states={[2, 1, 3]} variant="summary" />
    </View>
  );
}
