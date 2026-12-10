import { View } from "nsh";
import { TripShare } from "ely/travel";
import { sample } from "../samples/travel";

/** 1739 TripShare: sharing the ride live: a switch to share, who sees it, and a sheet with the link and where to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripShare checked contacts={sample.share_contacts} link={sample.share_link} variant="inline" />
      <TripShare contacts={sample.share_contacts} link={sample.share_link} variant="inline" />
    </View>
  );
}
