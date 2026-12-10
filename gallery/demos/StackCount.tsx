import { View } from "nsh";
import { StackCount } from "ely/game";

/** 2114 StackCount: a stack of one item: how many on counter cells out of the most a stack holds, and a stepper to split some off. */
export function Demo() {
  return (
    <View class="gap-6">
      <StackCount count={18} max={20} />
      <StackCount count={240} max={999} variant="ink" />
    </View>
  );
}
