import { View } from "nsh";
import { StoreSearchBar } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0608 StoreSearchBar: the store's search across departments: scope tabs, the recent searches under the field, and a camera key that searches by a photo. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoreSearchBar scopes={sample.departments} recent={sample.recent_searches} />
      <StoreSearchBar scopes={sample.departments} recent={sample.recent_searches} variant="inset" />
    </View>
  );
}
