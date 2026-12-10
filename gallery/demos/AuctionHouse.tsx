import { View } from "nsh";
import { AuctionHouse } from "ely/game";
import { sample } from "../samples/game";

/** 2162 AuctionHouse: the auction house: a search, the listings with quantity, current bid, buyout and time left, a bid to place on the chosen one, and a buyout key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AuctionHouse rows={sample.listings} bids={[40, 1200, 6, 300]} coin={2400} />
      <AuctionHouse rows={sample.listings} bids={[40, 1200, 6, 300]} coin={100} variant="ledger" />
    </View>
  );
}
