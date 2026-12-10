import { View } from "nsh";
import { CodeMinimap } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1256 CodeMinimap: a long file with its overview: the lines in view, and beside them every line's length as a thin bar trace with a slider to move the view. */
export function Demo() {
  return (
    <View class="gap-6">
      <CodeMinimap lines={sample.long_file} window={16} />
      <CodeMinimap lines={sample.long_file} window={16} variant="line" />
    </View>
  );
}
