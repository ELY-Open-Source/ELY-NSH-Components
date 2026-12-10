import { View } from "nsh";
import { ParentalRating } from "ely/media";
import { sample } from "../samples/media";

/** 1993 ParentalRating: a title's age rating: the rating in a heavy box, the body that gave it, and the reasons as tags. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParentalRating rating="PG-13" board={sample.board} reasons={sample.rating_reasons} />
      <ParentalRating rating="15" board={sample.board} reasons={sample.rating_reasons} variant="outline" size="large" />
    </View>
  );
}
