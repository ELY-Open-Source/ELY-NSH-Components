import { View } from "nsh";
import { WatchlistTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0362 WatchlistTable: watched instruments in a sortable table with a filter field; a press opens the instrument, the add key asks for another. */
export function Demo() {
  return (
    <View class="gap-6">
      <WatchlistTable rows={sample.watchlist} />
      <WatchlistTable rows={sample.watchlist} variant="striped" size="small" />
    </View>
  );
}
