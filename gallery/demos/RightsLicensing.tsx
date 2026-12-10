import { View } from "nsh";
import { RightsLicensing } from "ely/media";
import { sample } from "../samples/media";

/** 2067 RightsLicensing: the rights on a picture or clip: who owns it, the licence, where and until when it may be used, a warning when it runs out soon, and a key to renew. */
export function Demo() {
  return (
    <View class="gap-6">
      <RightsLicensing asset={sample.asset_captions[0]} owner={sample.agency} licence={sample.licence} regions={sample.regions} expires="2027-01-04" days={25} />
      <RightsLicensing asset={sample.asset_captions[1]} owner={sample.agency} licence={sample.licence} regions={sample.regions} expires="2028-06-30" days={568} variant="cells" />
    </View>
  );
}
