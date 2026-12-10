import { View } from "nsh";
import { MainMenu } from "ely/game";
import { sample } from "../samples/game";

/** 2091 MainMenu: the main menu: continue, new game, load, settings, credits and quit as a column of keys, continue only with a save, and the key hints under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <MainMenu saved last={sample.places[0]} />
      <MainMenu variant="quiet" />
    </View>
  );
}
