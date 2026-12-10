import { View } from "nsh";
import { DifficultySelect } from "ely/game";

/** 2102 DifficultySelect: choosing how hard the game is: each level as a card with what it changes, the challenge shown as rising bars, and a key to start. */
export function Demo() {
  return (
    <View class="gap-6">
      <DifficultySelect value={1} />
      <DifficultySelect value={3} variant="list" />
    </View>
  );
}
