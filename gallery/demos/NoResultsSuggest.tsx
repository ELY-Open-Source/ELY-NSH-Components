import { View } from "nsh";
import { NoResultsSuggest } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0621 NoResultsSuggest: a search that found nothing: the empty plate saying so, a spelling it may have meant, and popular departments to try. */
export function Demo() {
  return (
    <View class="gap-6">
      <NoResultsSuggest query={sample.typo} spelling={sample.query} popular={sample.departments} />
      <NoResultsSuggest query={sample.typo} popular={sample.departments} variant="inline" />
    </View>
  );
}
