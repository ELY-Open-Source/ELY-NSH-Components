import { View } from "nsh";
import { SearchResultsHeader } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0610 SearchResultsHeader: the head of the results: what was searched and how many came back, the sort, a grid or list switch, and the filters in force as removable chips. */
export function Demo() {
  return (
    <View class="gap-6">
      <SearchResultsHeader query={sample.query} results={248} filters={sample.active_filters} />
      <SearchResultsHeader query={sample.query} results={248} filters={sample.active_filters} variant="tray" />
    </View>
  );
}
