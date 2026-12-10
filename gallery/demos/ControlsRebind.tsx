import { View } from "nsh";
import { ControlsRebind } from "ely/game";
import { sample } from "../samples/game";

/** 2098 ControlsRebind: the actions and their keys: each action with its key cap, a press on a cap to listen for a new key, a warning where two actions share one, and a key to restore defaults. */
export function Demo() {
  return (
    <View class="gap-6">
      <ControlsRebind actions={sample.bind_actions} keys={sample.bind_keys} />
      <ControlsRebind actions={sample.bind_actions} keys={sample.bind_keys} variant="solid" />
    </View>
  );
}
