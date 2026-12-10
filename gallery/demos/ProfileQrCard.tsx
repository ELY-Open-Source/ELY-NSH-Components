import { View } from "nsh";
import { ProfileQrCard } from "ely/social";
import { sample } from "../samples/social";

/** 1893 ProfileQrCard: a card to be scanned: the profile's QR code printing in, the avatar, name and handle, the link with its copy key, and a share key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProfileQrCard name={sample.people[0]} handle={sample.handles[0]} url={sample.profile_url} />
      <ProfileQrCard name={sample.people[1]} handle={sample.handles[1]} url={sample.profile_url} variant="accent" />
    </View>
  );
}
