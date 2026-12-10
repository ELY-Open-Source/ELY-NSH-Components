import { View } from "nsh";
import { PackageDetection } from "ely/home";

/** 1551 PackageDetection: a parcel seen at the door: a notice with the time and keys to view the clip or dismiss, beside the snapshot. */
export function Demo() {
  return (
    <View class="gap-6">
      <PackageDetection src="asset:/gallery/assets/take1.png" spot="Front porch" time="11:20" />
      <PackageDetection src="asset:/gallery/assets/take4.png" spot="Side gate" time="16:05" variant="row" />
    </View>
  );
}
