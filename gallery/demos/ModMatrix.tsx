import { View } from "nsh";
import { ModMatrix } from "ely/audio";
import { sample } from "../samples/audio";

/** 1315 ModMatrix: what modulates what: a table of routes from source to target with an amount, and a row to add a route. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModMatrix sources={sample.mod_sources} targets={sample.mod_targets} routes={sample.mod_routes} />
      <ModMatrix sources={sample.mod_sources} targets={sample.mod_targets} routes={sample.mod_routes} variant="striped" />
    </View>
  );
}
