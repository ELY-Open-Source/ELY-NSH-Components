import { signal, View } from "nsh";
import { ConfirmQuit } from "ely/game";
import { Button } from "ely/ui";
import { sample } from "../samples/game";

/** 2107 ConfirmQuit: asking before quitting: what will be lost since the last save, a key to quit anyway and one to stay. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.quit_open} onPress={() => open.set(true)} /> <ConfirmQuit open={open()} since="14 min" variant="danger" onQuit={() => open.set(false)} onStay={() => open.set(false)} /></View>);
}
