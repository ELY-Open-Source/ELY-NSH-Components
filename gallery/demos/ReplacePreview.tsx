import { View } from "nsh";
import { ReplacePreview } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1260 ReplacePreview: replace across a file before doing it: find and replace fields, the file before and after the replace as a diff, and a key to replace all. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReplacePreview lines={sample.code_lines} find="config" replace="settings" />
      <ReplacePreview lines={sample.code_lines} find="config" replace="settings" variant="unified" />
    </View>
  );
}
