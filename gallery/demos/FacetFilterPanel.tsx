import { View } from "nsh";
import { FacetFilterPanel } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0611 FacetFilterPanel: the facets to narrow a search, each group's options ticked in place, applied with a key that says how many results they leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <FacetFilterPanel groups={sample.facets} options={sample.facet_options} results={248} />
      <FacetFilterPanel groups={sample.facets} options={sample.facet_options} results={248} variant="rail" />
    </View>
  );
}
