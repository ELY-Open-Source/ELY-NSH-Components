import { View } from "nsh";
import { CompanionPanel } from "ely/game";
import { sample } from "../samples/game";

/** 2127 CompanionPanel: the companions along: each one's portrait and role, how much they trust the player, and what they are told to do: follow, hold or attack. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompanionPanel names={sample.companions} roles={sample.companion_roles} trust={[82, 40, 65]} orders={[0, 1, 2]} />
      <CompanionPanel names={sample.companions} roles={sample.companion_roles} trust={[20, 90, 55]} orders={[2, 0, 0]} variant="solid" />
    </View>
  );
}
