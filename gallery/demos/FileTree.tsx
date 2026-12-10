import { View } from "nsh";
import { FileTree } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1160 FileTree: a repository's files as an outline with a size column, and a find field that narrows it to the names that match. */
export function Demo() {
  return (
    <View class="gap-6">
      <FileTree names={sample.tree_names} depths={sample.tree_depths} sizes={sample.tree_sizes} />
      <FileTree names={sample.tree_names} depths={sample.tree_depths} sizes={sample.tree_sizes} variant="outline" />
    </View>
  );
}
