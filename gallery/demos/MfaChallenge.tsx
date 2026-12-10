import { View } from "nsh";
import { MfaChallenge } from "ely/saas";
import { sample } from "../samples/saas";

/** 1052 MfaChallenge: the second step of signing in: the method picked, its code typed into cells, a timer before another code can be sent, and a tick to trust this device. */
export function Demo() {
  return (
    <View class="gap-6">
      <MfaChallenge methods={sample.mfa_methods} invalid={false} resend={Date.now() + 30000} />
      <MfaChallenge methods={sample.mfa_methods} invalid={true} resend={0} variant="pin" size="large" />
    </View>
  );
}
