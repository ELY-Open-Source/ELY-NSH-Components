import { View } from "nsh";
import { InteractPrompt } from "ely/game";
import { sample } from "../samples/game";

/** 2088 InteractPrompt: what the player can do with the thing in front of them: the key or button to press, the action, and a ring that fills while it is held. */
export function Demo() {
  return (
    <View class="gap-6">
      <InteractPrompt keys={["E"]} action={sample.actions[0]} />
      <InteractPrompt keys={["F"]} action={sample.actions[1]} variant="hold" />
    </View>
  );
}
