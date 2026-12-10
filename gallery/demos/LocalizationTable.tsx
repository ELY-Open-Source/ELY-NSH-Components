import { View } from "nsh";
import { LocalizationTable } from "ely/game";
import { sample } from "../samples/game";

/** 2182 LocalizationTable: the game's text in every language: each key's line per language in a table edited in place, the languages to show, and how many lines are still missing. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocalizationTable languages={sample.languages} rows={sample.loc_rows} />
      <LocalizationTable languages={sample.languages} rows={sample.loc_rows} variant="sheet" />
    </View>
  );
}
