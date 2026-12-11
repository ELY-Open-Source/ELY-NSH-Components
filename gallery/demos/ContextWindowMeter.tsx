import { View } from "nsh";
import { ContextWindowMeter } from "ely/ai";

/** 2544 ContextWindowMeter: how full the context window is: tokens used of the limit, the share as cells, what fills it in tiles, and a lamp when it is near the limit. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContextWindowMeter used={86000} limit={200000} sizes={[4, 12, 58, 12]} />
      <ContextWindowMeter used={182000} limit={200000} sizes={[4, 18, 132, 28]} variant="outline" />
    </View>
  );
}
