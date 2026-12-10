import { View } from "nsh";
import { ReleaseNotes } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1176 ReleaseNotes: what a release holds: a menu of versions, the release date and change count, the changes under sticky feature, fix and breaking bands, and the files to download. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReleaseNotes versions={sample.release_tags} dates={sample.release_dates} notes={sample.release_changes} kinds={sample.release_kinds} assets={sample.release_assets} />
      <ReleaseNotes versions={sample.release_tags} dates={sample.release_dates} notes={sample.release_changes} kinds={sample.release_kinds} assets={sample.release_assets} variant="cells" />
    </View>
  );
}
