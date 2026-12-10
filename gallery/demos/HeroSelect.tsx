import { View } from "nsh";
import { HeroSelect } from "ely/game";
import { sample } from "../samples/game";

/** 2134 HeroSelect: choosing a hero: the heroes as cards with their role, the ones teammates took held back, the seconds left, and a key to lock the choice in. */
export function Demo() {
  return (
    <View class="gap-6">
      <HeroSelect heroes={sample.heroes} roles={sample.hero_roles} taken={[1]} left={24} />
      <HeroSelect heroes={sample.heroes} roles={sample.hero_roles} taken={[0, 3]} left={6} variant="masonry" />
    </View>
  );
}
