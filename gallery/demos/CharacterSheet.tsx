import { View } from "nsh";
import { CharacterSheet } from "ely/game";
import { sample } from "../samples/game";

/** 2117 CharacterSheet: a character at a glance: portrait, name, class and level, the six attributes on a radar, and the stats they lead to. */
export function Demo() {
  return (
    <View class="gap-6">
      <CharacterSheet name={sample.heroes[0]} portrait={sample.portrait} job={sample.classes[0]} level={24} attributes={[14, 9, 12, 16, 8, 11]} stats={sample.derived} />
      <CharacterSheet name={sample.heroes[1]} portrait={sample.portrait} job={sample.classes[1]} level={7} attributes={[8, 15, 10, 9, 14, 12]} stats={sample.derived} variant="outline" />
    </View>
  );
}
