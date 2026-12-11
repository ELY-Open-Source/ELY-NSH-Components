import { View } from "nsh";
import { HandoffToHuman } from "ely/ai";
import { sample } from "../samples/ai";

/** 2564 HandoffToHuman: handing a conversation to a person: why the agent is handing off, who is on hand and their status, your place in the queue, and keys to hand off or stay. */
export function Demo() {
  return (
    <View class="gap-6">
      <HandoffToHuman reason={sample.handoff_reason} people={sample.handoff_people} statuses={[0, 1, 2, 0]} queue={3} />
      <HandoffToHuman reason={sample.handoff_reason} people={sample.handoff_people} statuses={[0, 1, 2, 0]} queue={1} variant="roster" />
    </View>
  );
}
