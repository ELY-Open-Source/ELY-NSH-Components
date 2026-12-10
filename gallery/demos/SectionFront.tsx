import { View } from "nsh";
import { SectionFront } from "ely/media";
import { sample } from "../samples/media";

/** 1967 SectionFront: a section's front page: its large title with a search, tabs for its desks, and the stories of the chosen desk. */
export function Demo() {
  return (
    <View class="gap-6">
      <SectionFront title={sample.sections[0]} desks={sample.desks} headlines={sample.headlines} details={sample.headline_details} />
      <SectionFront title={sample.sections[1]} desks={sample.desks} headlines={sample.headlines} details={sample.headline_details} variant="ink" />
    </View>
  );
}
