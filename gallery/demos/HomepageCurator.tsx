import { View } from "nsh";
import { HomepageCurator } from "ely/media";
import { sample } from "../samples/media";

/** 2059 HomepageCurator: laying out the front page: the slots from lead down, the story in each, keys to move a story up or down, and a key to publish the layout. */
export function Demo() {
  return (
    <View class="gap-6">
      <HomepageCurator stories={sample.headlines} slots={sample.slots} />
      <HomepageCurator stories={sample.headlines} slots={sample.slots} variant="index" />
    </View>
  );
}
