import { View } from "nsh";
import { HallucinationFlag } from "ely/ai";
import { sample } from "../samples/ai";

/** 2600 HallucinationFlag: flagging a made-up claim: the answer with the claim marked, what the sources say, the kinds of error to tick, and a key to flag it. */
export function Demo() {
  return (
    <View class="gap-6">
      <HallucinationFlag text={sample.hf_text} claim={sample.hf_claim} evidence={sample.hf_evidence} />
      <HallucinationFlag text={sample.hf_text} claim={sample.hf_claim} evidence={sample.hf_evidence} variant="underline" />
    </View>
  );
}
