import { View } from "nsh";
import { EditorTabs } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1254 EditorTabs: the files open in an editor: a tab per file with a dot on unsaved ones, the shown file's text, and a line counting unsaved files. */
export function Demo() {
  return (
    <View class="gap-6">
      <EditorTabs names={sample.open_files} bodies={sample.file_bodies} edited={[1]} />
      <EditorTabs names={sample.open_files} bodies={sample.file_bodies} edited={[0, 2]} variant="strip" />
    </View>
  );
}
