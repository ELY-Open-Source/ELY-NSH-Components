import { View } from "nsh";
import { MvpCard } from "ely/game";
import { sample } from "../samples/game";

/** 2141 MvpCard: the player of the match: their face, name and hero, the number that earned it, an MVP badge, and a key to commend them. */
export function Demo() {
  return (
    <View class="gap-6">
      <MvpCard name={sample.players[0]} hero={sample.heroes[0]} feat={sample.feats[0]} value={4210} />
      <MvpCard name={sample.players[2]} hero={sample.heroes[2]} feat={sample.feats[1]} value={14} variant="ink" />
    </View>
  );
}
