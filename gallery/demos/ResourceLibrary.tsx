import { View } from "nsh";
import { ResourceLibrary } from "ely/education";
import { sample } from "../samples/education";

/** 1000 ResourceLibrary: a department's teaching files: the folder path, its folders and files with size, date and kind as a list or grid, and a key to upload into the folder shown. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResourceLibrary path={sample.lib_path} folders={sample.lib_folders} rows={sample.lib_rows} />
      <ResourceLibrary path={sample.lib_path} folders={sample.lib_folders} rows={sample.lib_rows} variant="grid" />
    </View>
  );
}
