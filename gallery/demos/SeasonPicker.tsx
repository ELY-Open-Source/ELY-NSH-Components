import { View } from "nsh";
import { SeasonPicker } from "ely/media";
import { sample } from "../samples/media";

/** 1990 SeasonPicker: choosing a season: a list of the seasons with the year each aired, and the episode count of the one chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeasonPicker seasons={sample.seasons} years={sample.season_years} counts={[8, 10, 6]} />
      <SeasonPicker seasons={sample.seasons} years={sample.season_years} counts={[8, 10, 6]} value={1} variant="quiet" />
    </View>
  );
}
