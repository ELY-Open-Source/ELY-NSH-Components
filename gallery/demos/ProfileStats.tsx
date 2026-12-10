import { View } from "nsh";
import { ProfileStats } from "ely/social";

/** 1882 ProfileStats: a profile's figures side by side: posts, followers and following, each rolling like an odometer, each a key to its list. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfileStats values={[128, 4210, 312]} />
      <ProfileStats values={[12, 38, 90]} variant="delta" />
    </View>
  );
}
