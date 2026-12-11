import { View } from "nsh";
import { ServiceSearch } from "ely/gov";
import { sample } from "../samples/gov";

/** 2414 ServiceSearch: searching the services: a search bar with scopes and recent searches, and the matches with their department in a table to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceSearch services={sample.services} departments={sample.departments} recent={sample.recent_searches} />
      <ServiceSearch services={sample.services} departments={sample.departments} recent={sample.recent_searches} variant="inset" />
    </View>
  );
}
