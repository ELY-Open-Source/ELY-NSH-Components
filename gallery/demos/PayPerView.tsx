import { View } from "nsh";
import { PayPerView } from "ely/media";
import { sample } from "../samples/media";

/** 2038 PayPerView: buying one show: the poster in a drafting frame, what it is and when it starts, the count to the start, the price and a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayPerView poster={sample.frame} title={sample.event_title} starts={1797580800000} price="$9.99" />
      <PayPerView poster={sample.frame} title={sample.event_title} starts={1797580800000} price="$9.99" variant="ruler" />
    </View>
  );
}
