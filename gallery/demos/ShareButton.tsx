import { View } from "nsh";
import { ShareButton } from "ely/social";
import { sample } from "../samples/social";

/** 1871 ShareButton: a share key that opens the share sheet: where to send it, the link with its copy key, and who may open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShareButton link={sample.link_url} targets={sample.share_targets} />
      <ShareButton link={sample.link_url} targets={sample.share_targets} variant="inline" />
    </View>
  );
}
