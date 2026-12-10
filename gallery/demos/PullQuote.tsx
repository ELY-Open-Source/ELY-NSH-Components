import { View } from "nsh";
import { PullQuote } from "ely/media";
import { sample } from "../samples/media";

/** 1960 PullQuote: a line lifted out of a story and set large between rules, with who said it and a key to share it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PullQuote quote={sample.quote} cite={sample.quote_cite} />
      <PullQuote quote={sample.quote} cite={sample.quote_cite} variant="mark" />
    </View>
  );
}
