import { signal, View } from "nsh";
import { GameOverScreen } from "ely/game";
import { Button } from "ely/ui";
import { sample } from "../samples/game";

/** 2105 GameOverScreen: the run has ended: the defeat in large type, how long the player lasted with the foes beaten and score, and keys to retry, load the last save or quit. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.game_over_open} onPress={() => open.set(true)} /> <GameOverScreen open={open()} lasted="18:42" beaten={37} score={12840} onRetry={() => open.set(false)} onQuit={() => open.set(false)} onLoad={() => open.set(false)} /></View>);
}
