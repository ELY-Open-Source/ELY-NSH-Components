import { View } from "nsh";
import { EditorGutter } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1255 EditorGutter: the gutter beside code: each line's number, a mark for added, changed or deleted lines, a key to set or clear a breakpoint, and the line itself. */
export function Demo() {
  return (
    <View class="gap-6">
      <EditorGutter lines={sample.code_lines} start={40} changes={sample.line_changes} breakpoints={[42]} />
      <EditorGutter lines={sample.code_lines} start={40} changes={sample.line_changes} breakpoints={[42]} variant="outline" />
    </View>
  );
}
