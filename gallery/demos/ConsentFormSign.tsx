import { View } from "nsh";
import { ConsentFormSign } from "ely/medical";
import { sample } from "../samples/medical";

/** 0833 ConsentFormSign: consent before a procedure: the terms read to the end and accepted, then signed on the glass, with the signature kept once there is ink. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConsentFormSign title={sample.procedure} terms={sample.consent_terms} />
      <ConsentFormSign title={sample.procedure} terms={sample.consent_terms} variant="ink" size="large" />
    </View>
  );
}
