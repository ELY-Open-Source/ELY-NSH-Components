import { View } from "nsh";
import { LiveShoppingCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0623 LiveShoppingCard: a live shopping stream: the muted video with its live mark and watcher count, the product being shown pinned under it with a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveShoppingCard src={sample.stream} title={sample.show} viewers={1284} product={sample.products[0]} price={sample.prices[0]} />
      <LiveShoppingCard src={sample.stream} title={sample.show} viewers={1284} product={sample.products[1]} price={sample.prices[1]} variant="bare" />
    </View>
  );
}
