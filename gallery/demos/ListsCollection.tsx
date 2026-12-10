import { View } from "nsh";
import { ListsCollection } from "ely/travel";
import { sample } from "../samples/travel";

/** 1816 ListsCollection: the user's lists of places as cards with their counts, and a key to start a new list. */
export function Demo() {
  return (
    <View class="gap-6">
      <ListsCollection lists={sample.place_lists} meta={sample.place_list_meta} />
      <ListsCollection lists={sample.place_lists} meta={sample.place_list_meta} variant="masonry" />
    </View>
  );
}
