import { View } from "nsh";
import { TermsAcceptance } from "ely/banking";
import { sample } from "../samples/banking";

/** 0576 TermsAcceptance: the account's terms read to the end before they can be accepted, marketing consent kept separate, the full PDF one link away. */
export function Demo() {
  return (
    <View class="gap-6">
      <TermsAcceptance terms={sample.terms} />
      <TermsAcceptance terms={sample.terms} variant="ink" />
    </View>
  );
}
