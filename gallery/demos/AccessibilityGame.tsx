import { View } from "nsh";
import { AccessibilityGame } from "ely/game";
import { sample } from "../samples/game";

/** 2101 AccessibilityGame: play your way: a colour filter, aim assist strength, game speed, and the helps to turn on, such as holding instead of mashing and less camera shake. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessibilityGame filter={0} assist={40} speed={100} helps={sample.helps_on} />
      <AccessibilityGame filter={2} assist={80} speed={70} variant="card" />
    </View>
  );
}
