import { View } from "nsh";
import { CampaignLanding } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0678 CampaignLanding: the top of a campaign page: a bled photo, the campaign's headline and line, the time left, its offers as a strip of readings and the key to shop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CampaignLanding title={sample.campaigns[0]} body={sample.campaign_lines[0]} src={sample.photos[0]} ends={Date.now() + 3 * 86400e3} offers={sample.offer_names} values={sample.offer_values} />
      <CampaignLanding title={sample.campaigns[1]} body={sample.campaign_lines[1]} src={sample.photos[1]} ends={Date.now() + 3 * 86400e3} offers={sample.offer_names} values={sample.offer_values} variant="ink" />
    </View>
  );
}
