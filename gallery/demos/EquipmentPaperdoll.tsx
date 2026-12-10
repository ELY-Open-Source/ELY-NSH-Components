import { View } from "nsh";
import { EquipmentPaperdoll } from "ely/game";
import { sample } from "../samples/game";

/** 2112 EquipmentPaperdoll: what the character wears: a slot for head, chest, hands, legs, feet, weapon, off hand and ring around the portrait, and the gear score they add up to. */
export function Demo() {
  return (
    <View class="gap-6">
      <EquipmentPaperdoll portrait={sample.portrait} worn={sample.worn} icons={sample.item_icons} score={486} />
      <EquipmentPaperdoll portrait={sample.portrait} worn={sample.worn} icons={sample.item_icons} score={212} variant="film" />
    </View>
  );
}
