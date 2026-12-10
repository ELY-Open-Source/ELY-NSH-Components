import { signal, View } from "nsh";
import { MessageActionsMenu } from "ely/social";
import { Button } from "ely/ui";
import { sample } from "../samples/social";

/** 1856 MessageActionsMenu: what can be done to a held message: a row of quick reactions over reply, forward, copy, pin and edit keys, and delete set apart in red. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.hold_message} onPress={() => open.set(true)} /> <MessageActionsMenu open={open()} preview={sample.short_message} onClose={() => open.set(false)} onAct={() => open.set(false)} /></View>);
}
