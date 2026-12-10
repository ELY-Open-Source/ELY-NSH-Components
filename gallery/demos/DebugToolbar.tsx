import { View } from "nsh";
import { DebugToolbar } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1262 DebugToolbar: the debugger's keys: a lamp and line for where the program stopped, then continue or pause, step over, step into, step out, restart and stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <DebugToolbar halted={true} location={sample.debug_location} />
      <DebugToolbar location={sample.debug_location} variant="keys" />
    </View>
  );
}
