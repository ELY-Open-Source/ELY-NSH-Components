import { View } from "nsh";
import { GachaBanner } from "ely/game";
import { sample } from "../samples/game";

/** 2153 GachaBanner: a summoning banner: the featured character's art and name, the boosted rate, when the banner ends, and keys to summon once or ten times with what each costs. */
export function Demo() {
  return (
    <View class="gap-6">
      <GachaBanner art={sample.art} featured={sample.heroes[0]} rate="0.6%" ends={Date.now() + 1000 * 60 * 60 * 24 * 9} cost={160} />
      <GachaBanner art={sample.art} featured={sample.heroes[1]} rate="1.2%" ends={Date.now() + 1000 * 60 * 60 * 5} cost={160} variant="plate" />
    </View>
  );
}
