import { View } from "nsh";
import { LostAndFound } from "ely/gov";
import { sample } from "../samples/gov";

/** 2499 LostAndFound: lost and found: a search over found items and lost reports, the found items as photos with captions, and a key to report something lost. */
export function Demo() {
  return (
    <View class="gap-6">
      <LostAndFound photos={sample.found_photos} captions={sample.found_captions} recent={sample.lost_searches} />
      <LostAndFound photos={sample.found_photos} captions={sample.found_captions} recent={sample.lost_searches} variant="strip" />
    </View>
  );
}
