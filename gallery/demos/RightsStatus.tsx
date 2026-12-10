import { View } from "nsh";
import { RightsStatus } from "ely/video";
import { sample } from "../samples/video";

/** 1443 RightsStatus: whether a clip may be used: the clearance tag, the license, territory and expiry, and a warning with a key to ask for more. */
export function Demo() {
  return (
    <View class="gap-6">
      <RightsStatus status={0} terms={sample.rights_terms} />
      <RightsStatus status={2} terms={sample.rights_terms} variant="cells" />
    </View>
  );
}
