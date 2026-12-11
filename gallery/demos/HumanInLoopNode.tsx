import { View } from "nsh";
import { HumanInLoopNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2609 HumanInLoopNode: a step that waits for a person: what they are asked, who is asked, the time left to answer, and keys to approve or send back. */
export function Demo() {
  return (
    <View class="gap-6">
      <HumanInLoopNode message={sample.hil_message} people={sample.handoff_people} assignee={0} deadline={Date.now() + 5400000} />
      <HumanInLoopNode message={sample.hil_message} people={sample.handoff_people} assignee={1} deadline={Date.now() + 600000} variant="inline" />
    </View>
  );
}
