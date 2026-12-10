import { View } from "nsh";
import { VersionCompare } from "ely/video";
import { sample } from "../samples/video";

/** 1468 VersionCompare: two versions side by side: the versions to set left and right, and a divider to wipe between their frames. */
export function Demo() {
  return (
    <View class="gap-6">
      <VersionCompare versions={sample.versions} frames={sample.frames} />
      <VersionCompare versions={sample.versions} frames={sample.frames} variant="fade" />
    </View>
  );
}
