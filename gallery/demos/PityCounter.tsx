import { View } from "nsh";
import { PityCounter } from "ely/game";

/** 2155 PityCounter: how close the guarantee is: summons since the last top prize on a dial, the share of the way to the sure one as LEDs, and when the odds start rising. */
export function Demo() {
  return (
    <View class="gap-6">
      <PityCounter pulls={52} hard={90} soft={74} />
      <PityCounter pulls={81} hard={90} soft={74} variant="dot" />
    </View>
  );
}
