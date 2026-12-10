import { View } from "nsh";
import { VersionStack } from "ely/video";
import { sample } from "../samples/video";

/** 1467 VersionStack: the versions of a cut, oldest first, with when each was uploaded and what changed, and a key to upload the next. */
export function Demo() {
  return (
    <View class="gap-6">
      <VersionStack versions={sample.versions} times={sample.version_times} notes={sample.version_notes} current={2} />
      <VersionStack versions={sample.versions} times={sample.version_times} notes={sample.version_notes} current={1} variant="ledger" />
    </View>
  );
}
