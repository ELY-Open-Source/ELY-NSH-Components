import { View } from "nsh";
import { VersionHistory } from "ely/media";
import { sample } from "../samples/media";

/** 2069 VersionHistory: the saved versions of a story: who saved each and when, two versions compared line by line, and a key to restore the older. */
export function Demo() {
  return (
    <View class="gap-6">
      <VersionHistory versions={sample.versions} authors={sample.version_notes} before={sample.before_lines} after={sample.after_lines} />
      <VersionHistory versions={sample.versions} authors={sample.version_notes} before={sample.before_lines} after={sample.after_lines} variant="unified" />
    </View>
  );
}
