import { View } from "nsh";
import { StockFootageSearch } from "ely/video";
import { sample } from "../samples/video";

/** 1441 StockFootageSearch: searching stock footage: a search with scopes and recent searches, and the results as pictures with their length. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockFootageSearch recent={sample.stock_recent} results={sample.frames} captions={sample.stock_captions} />
      <StockFootageSearch recent={sample.stock_recent} results={sample.frames} captions={sample.stock_captions} variant="strip" />
    </View>
  );
}
