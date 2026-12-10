import { View } from "nsh";
import { BioSection } from "ely/social";
import { sample } from "../samples/social";

/** 1884 BioSection: the about part of a profile: the bio folded to three lines, pronouns as tags, the place and join date, and the website as an outside link. */
export function Demo() {
  return (
    <View class="gap-6">
      <BioSection bio={sample.bio} pronouns={sample.pronouns} details={sample.bio_details} website={sample.website} />
      <BioSection bio={sample.bio} pronouns={[]} details={sample.bio_details} website={sample.website} variant="cells" />
    </View>
  );
}
