import { View } from "nsh";
import { BuffIcons } from "ely/game";
import { sample } from "../samples/game";

/** 2083 BuffIcons: the effects on the player as keys, each with what it does on hover and the seconds it lasts, the harmful ones marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <BuffIcons names={sample.buffs} effects={sample.buff_effects} seconds={[30, 12, 8]} harmful={[2]} />
      <BuffIcons names={sample.buffs} effects={sample.buff_effects} seconds={[5, 40, 3]} harmful={[1]} variant="outline" />
    </View>
  );
}
