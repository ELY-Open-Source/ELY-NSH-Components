import { View } from "nsh";
import { LimitedOffer } from "ely/game";
import { sample } from "../samples/game";

/** 2158 LimitedOffer: an offer for a short time: what it is, the time left on segments, how much of the stock is gone, the limit per player, and a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LimitedOffer title={sample.offers[0]} detail={sample.offer_details[0]} ends={Date.now() + 1000 * 60 * 60 * 20} gone={64} price="$9.99" />
      <LimitedOffer title={sample.offers[1]} detail={sample.offer_details[1]} ends={Date.now() + 1000 * 60 * 42} gone={91} price="$4.99" variant="warning" />
    </View>
  );
}
