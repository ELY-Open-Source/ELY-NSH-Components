import { signal, View } from "nsh";
import { PauseMenu } from "ely/game";
import { Button } from "ely/ui";
import { sample } from "../samples/game";

/** 2092 PauseMenu: the game paused: a dialog with the time played, resume, settings, restart from checkpoint and quit to the menu. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.pause_open} onPress={() => open.set(true)} /> <PauseMenu open={open()} played="2:41:09" onPick={() => open.set(false)} onClose={() => open.set(false)} /></View>);
}
