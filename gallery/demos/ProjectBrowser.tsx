import { View } from "nsh";
import { ProjectBrowser } from "ely/audio";
import { sample } from "../samples/audio";

/** 1291 ProjectBrowser: the projects on disk: a search over them, the folders and project files, and the chosen project's tempo, length and last save. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProjectBrowser path={sample.project_path} folders={sample.project_folders} rows={sample.project_rows} details={sample.project_details} />
      <ProjectBrowser path={sample.project_path} folders={sample.project_folders} rows={sample.project_rows} details={sample.project_details} variant="grid" />
    </View>
  );
}
