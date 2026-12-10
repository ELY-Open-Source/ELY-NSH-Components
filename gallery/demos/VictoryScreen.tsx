import { View } from "nsh";
import { VictoryScreen } from "ely/game";
import { sample } from "../samples/game";

/** 2106 VictoryScreen: the level won: the rank earned as lit pads, the experience gained filling toward the next level, the rewards picked up, and a key to go on. */
export function Demo() {
  return (
    <View class="gap-6">
      <VictoryScreen rank={4} xp={72} gained={1450} rewards={sample.rewards} />
      <VictoryScreen rank={2} xp={15} gained={300} variant="bars" />
    </View>
  );
}
