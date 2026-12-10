import { View } from "nsh";
import { SearchSuggestions } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0609 SearchSuggestions: suggestions under the search field as you type, each with its department; a row searches it, its arrow copies it up into the field. */
export function Demo() {
  return (
    <View class="gap-6">
      <SearchSuggestions terms={sample.suggestions} departments={sample.suggestion_departments} />
      <SearchSuggestions terms={sample.suggestions} departments={sample.suggestion_departments} variant="quiet" />
    </View>
  );
}
