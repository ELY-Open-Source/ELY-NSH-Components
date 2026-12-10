import { View } from "nsh";
import { SavedPlaces } from "ely/travel";
import { sample } from "../samples/travel";

/** 1815 SavedPlaces: the places the user saved: views for all, home and work, favourites and want to go with their counts, the places in the view, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <SavedPlaces places={sample.saved_places} addresses={sample.saved_addresses} counts={sample.saved_counts} />
      <SavedPlaces places={sample.saved_places} addresses={sample.saved_addresses} counts={sample.saved_counts} current={2} variant="index" />
    </View>
  );
}
