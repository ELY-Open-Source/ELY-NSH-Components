import { View } from "nsh";
import { TagFilter } from "ely/audio";
import { sample } from "../samples/audio";

/** 1344 TagFilter: narrowing a sound library by tags: chips per tag, your own tags to add, how many sounds match, and a key to clear the filter. */
export function Demo() {
  return (
    <View class="gap-6">
      <TagFilter tags={sample.library_tags} chosen={sample.chosen_tags} custom={sample.my_tags} matches={128} />
      <TagFilter tags={sample.library_tags} chosen={[]} custom={[]} matches={2410} variant="accent" />
    </View>
  );
}
