import { View } from "nsh";
import { AffiliateLink } from "ely/media";
import { sample } from "../samples/media";

/** 2043 AffiliateLink: a product the creator earns from: its picture, name and price, a buy link and a copy key for the link, and the line saying they earn from it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AffiliateLink src={sample.product} name={sample.products[0]} price="$49.00" store={sample.stores[0]} url={sample.affiliate_url} />
      <AffiliateLink src={sample.product} name={sample.products[1]} price="$129.00" store={sample.stores[1]} url={sample.affiliate_url} variant="rail" />
    </View>
  );
}
