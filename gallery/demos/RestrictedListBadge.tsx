import { View } from "nsh";
import { RestrictedListBadge } from "ely/finance";
import { sample } from "../samples/finance";

/** 0448 RestrictedListBadge: a restricted instrument marked by a live badge and stop icon, the restriction's reason on its tooltip. */
export function Demo() {
  return (
    <View class="gap-6">
      <RestrictedListBadge reason={sample.restricted} />
      <RestrictedListBadge reason={sample.restricted} variant="ink" size="large" />
    </View>
  );
}
