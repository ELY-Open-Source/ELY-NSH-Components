import { View } from "nsh";
import { SkinSelector } from "ely/game";
import { sample } from "../samples/game";

/** 2121 SkinSelector: skins for a hero: each one's picture to swipe through, its name and rarity, owned or its price, and a key to wear or buy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkinSelector pictures={sample.shots} names={sample.skins} prices={sample.skin_prices} worn={0} />
      <SkinSelector pictures={sample.shots} names={sample.skins} prices={sample.skin_prices} worn={1} variant="peek" />
    </View>
  );
}
