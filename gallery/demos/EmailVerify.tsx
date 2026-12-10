import { View } from "nsh";
import { EmailVerify } from "ely/saas";
import { sample } from "../samples/saas";

/** 1053 EmailVerify: confirming an email: a plate saying where the code went, the code in cells, and keys to send it again or fix the address. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmailVerify email={sample.email} invalid={false} />
      <EmailVerify email={sample.email} invalid={true} variant="inline" />
    </View>
  );
}
