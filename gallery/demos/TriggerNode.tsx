import { View } from "nsh";
import { TriggerNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2610 TriggerNode: what starts a workflow: the trigger kind, a switch to listen for it, and when it next fires. */
export function Demo() {
  return (
    <View class="gap-6">
      <TriggerNode kind={1} live next={sample.trigger_next} />
      <TriggerNode kind={2} next={sample.trigger_next_2} variant="dot" />
    </View>
  );
}
