import { View } from "nsh";
import { AwayModeToggle } from "ely/home";
import { sample } from "../samples/home";

/** 1530 AwayModeToggle: away mode: a switch, and what it does while on, each ticked or not. */
export function Demo() {
  return (
    <View class="gap-6">
      <AwayModeToggle checked actions={sample.away_actions} />
      <AwayModeToggle actions={[]} variant="dot" />
    </View>
  );
}
