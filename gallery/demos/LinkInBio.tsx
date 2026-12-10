import { View } from "nsh";
import { LinkInBio } from "ely/social";
import { sample } from "../samples/social";

/** 1894 LinkInBio: the links on a profile, one key each with its site under it, numbered down the column, and an add key for the owner. */
export function Demo() {
  return (
    <View class="gap-6">
      <LinkInBio titles={sample.link_titles} urls={sample.link_urls} />
      <LinkInBio titles={sample.link_titles} urls={sample.link_urls} variant="primary" />
    </View>
  );
}
