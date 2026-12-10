import { signal, View } from "nsh";
import { BlockConfirm } from "ely/social";
import { Button } from "ely/ui";
import { sample } from "../samples/social";

/** 1944 BlockConfirm: the question before blocking: what blocking does, a box to report them too, and cancel and block keys. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.block_open} onPress={() => open.set(true)} /> <BlockConfirm open={open()} name={sample.blocked[0]} onCancel={() => open.set(false)} onBlock={() => open.set(false)} /></View>);
}
