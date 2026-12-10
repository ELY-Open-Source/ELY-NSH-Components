import { View } from "nsh";
import { CooldownRing } from "ely/game";
import { sample } from "../samples/game";

/** 2082 CooldownRing: one ability recharging: a ring sweeping back to full, the seconds left in its middle, and its name under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CooldownRing name={sample.skills[0]} left={0} total={8} />
      <CooldownRing name={sample.skills[1]} left={5} total={12} variant="segments" size="large" />
    </View>
  );
}
