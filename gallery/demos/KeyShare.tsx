import { signal, View } from "nsh";
import { KeyShare } from "ely/car";
import { Button } from "ely/ui";
import { sample } from "../samples/car";

/** 1715 KeyShare: lending the car: addresses to send a key to, the access it gives, and a send key that counts them. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.share_key_open} onPress={() => open.set(true)} /> <KeyShare open={open()} onSend={() => open.set(false)} onCancel={() => open.set(false)} /> <KeyShare variant="inline" /></View>);
}
