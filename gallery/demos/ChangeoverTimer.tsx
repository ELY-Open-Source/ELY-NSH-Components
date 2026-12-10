import { View } from "nsh";
import { ChangeoverTimer } from "ely/industry";
import { sample } from "../samples/industry";

/** 2237 ChangeoverTimer: timing a changeover: minutes and seconds gone on segments against the target, the changeover steps with the current one, and keys to run, stop and go to the next step. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChangeoverTimer elapsed={754} target={900} steps={sample.smed_steps} step={2} running />
      <ChangeoverTimer elapsed={1032} target={900} steps={sample.smed_steps} step={4} variant="lcd" />
    </View>
  );
}
