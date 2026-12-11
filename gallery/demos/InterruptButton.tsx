import { View } from "nsh";
import { InterruptButton } from "ely/ai";

/** 2555 InterruptButton: stopping a running agent: a lamp lit while it runs with the seconds so far, a key held down to stop it, and the shortcut that does the same. */
export function Demo() {
  return (
    <View class="gap-6">
      <InterruptButton running elapsed={12.4} />
      <InterruptButton elapsed={0} variant="confirm" />
    </View>
  );
}
