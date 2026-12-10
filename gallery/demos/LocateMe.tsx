import { View } from "nsh";
import { LocateMe } from "ely/travel";

/** 1807 LocateMe: finding the user on the map: a key to centre on them, a key to keep following, and how sure the fix is. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocateMe accuracy={8} />
      <LocateMe pressed accuracy={25} variant="primary" />
    </View>
  );
}
