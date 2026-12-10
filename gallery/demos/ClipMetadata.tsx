import { View } from "nsh";
import { ClipMetadata } from "ely/video";
import { sample } from "../samples/video";

/** 1427 ClipMetadata: a clip's metadata to edit, in groups: shot, camera and rights fields with a filter. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipMetadata fields={sample.meta_fields} groups={sample.meta_groups} values={sample.meta_values} />
      <ClipMetadata fields={sample.meta_fields} groups={sample.meta_groups} values={sample.meta_values} variant="bare" />
    </View>
  );
}
