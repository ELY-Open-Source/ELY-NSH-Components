import { View } from "nsh";
import { HotelSearch } from "ely/travel";
import { sample } from "../samples/travel";

/** 1793 HotelSearch: searching stays: a search bar over city, hotel or landmark with recent searches, the stay's dates, and the star ratings to show. */
export function Demo() {
  return (
    <View class="gap-6">
      <HotelSearch recent={sample.hotel_recent} dates={sample.stay_dates} />
      <HotelSearch recent={sample.hotel_recent} dates={sample.stay_dates} variant="inset" />
    </View>
  );
}
