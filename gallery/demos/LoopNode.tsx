import { View } from "nsh";
import { LoopNode } from "ely/ai";
import { sample } from "../samples/ai";

/** 2608 LoopNode: a loop on the board: the list it walks, the most passes allowed, the pass it is on and how far through the list it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoopNode lists={sample.loop_lists} list={0} max={100} pass={37} total={120} />
      <LoopNode lists={sample.loop_lists} list={1} max={10} pass={2} total={8} variant="spin" />
    </View>
  );
}
