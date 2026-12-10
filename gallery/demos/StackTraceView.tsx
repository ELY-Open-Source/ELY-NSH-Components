import { View } from "nsh";
import { StackTraceView } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1205 StackTraceView: a stack trace read top down: a switch between the app's frames and all frames, the frames with their file and line, and the chosen frame's source with the line marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <StackTraceView frames={sample.stack_frames} files={sample.stack_files} app={sample.stack_app} sources={sample.stack_sources} lines={sample.stack_lines} />
      <StackTraceView frames={sample.stack_frames} files={sample.stack_files} app={sample.stack_app} sources={sample.stack_sources} lines={sample.stack_lines} variant="bare" />
    </View>
  );
}
