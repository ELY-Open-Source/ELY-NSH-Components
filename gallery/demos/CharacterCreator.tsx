import { View } from "nsh";
import { CharacterCreator } from "ely/game";
import { sample } from "../samples/game";

/** 2120 CharacterCreator: making a character: their name, a body type, height and build on sliders, an armor dye, and a key to roll a random look. */
export function Demo() {
  return (
    <View class="gap-6">
      <CharacterCreator name={sample.heroes[0]} body={1} height={62} build={40} dye={2} />
      <CharacterCreator height={30} build={80} dye={5} variant="grid" />
    </View>
  );
}
