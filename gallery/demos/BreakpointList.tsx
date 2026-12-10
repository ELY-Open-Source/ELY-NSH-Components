import { View } from "nsh";
import { BreakpointList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1263 BreakpointList: the breakpoints set: each as a box to tick on or off with its file, line and condition, a switch to stop on thrown errors, and a confirm to remove them all. */
export function Demo() {
  return (
    <View class="gap-6">
      <BreakpointList places={sample.bp_places} conditions={sample.bp_conditions} enabled={sample.bp_enabled} />
      <BreakpointList places={sample.bp_places} conditions={sample.bp_conditions} enabled={sample.bp_enabled} checked={true} variant="cards" />
    </View>
  );
}
