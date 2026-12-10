import { View } from "nsh";
import { CallStackPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1265 CallStackPanel: the call stack when paused: a pick of thread, the frames from innermost out, and the chosen frame's function, file, line and module. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallStackPanel threads={sample.threads} functions={sample.stack_functions} files={sample.stack_files} lines={sample.stack_lines} modules={sample.stack_modules} />
      <CallStackPanel threads={sample.threads} functions={sample.stack_functions} files={sample.stack_files} lines={sample.stack_lines} modules={sample.stack_modules} variant="rows" />
    </View>
  );
}
